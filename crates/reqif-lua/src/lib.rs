//! Sandboxed Lua policy evaluation over detached ReqIF snapshots.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fmt,
    rc::Rc,
};

use mlua::{
    Error as LuaError, HookTriggers, Lua, LuaOptions, StdLib, Table, Value as LuaValue, VmState,
};
use regex::RegexBuilder;
use reqif_core::{
    events::Value,
    model::{
        kinds::ReqIfPayloadKind as PayloadKind,
        kinds::{
            ReqIfAssociationKind as Role, ReqIfAttributeKind as AttributeKind,
            ReqIfNodeKind as Kind,
        },
    },
    store::{Location, Node, Store},
};

const DEFAULT_INSTRUCTION_LIMIT: u32 = 1_000_000;
const DEFAULT_MEMORY_LIMIT: usize = 64 * 1024 * 1024;
const HOOK_INTERVAL: u32 = 1_000;

/// Severity assigned to a policy diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// A diagnostic reported by a Lua policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyDiagnostic {
    pub severity: Severity,
    pub rule: String,
    pub message: String,
    pub subject: Option<String>,
    pub location: Option<Location>,
    pub related: Vec<Location>,
}

/// Failure to compile or execute a policy.
#[derive(Debug)]
pub struct PolicyError {
    script_name: String,
    source: LuaError,
}

impl PolicyError {
    pub fn script_name(&self) -> &str {
        &self.script_name
    }
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Lua policy {:?} failed: {}",
            self.script_name, self.source
        )
    }
}

impl std::error::Error for PolicyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// A named Lua policy script. Each call to [`LuaPolicy::run`] creates a fresh VM.
#[derive(Clone, Debug)]
pub struct LuaPolicy {
    name: String,
    script: String,
    instruction_limit: u32,
    allow_print: bool,
    memory_limit: usize,
}

impl LuaPolicy {
    pub fn new(name: impl Into<String>, script: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            script: script.into(),
            instruction_limit: DEFAULT_INSTRUCTION_LIMIT,
            allow_print: false,
            memory_limit: DEFAULT_MEMORY_LIMIT,
        }
    }

    /// Changes the per-run Lua VM instruction limit, sampled every 1,000 instructions.
    ///
    /// [`Self::run`] rejects zero and returns an error if a sample exceeds the limit.
    pub fn with_instruction_limit(mut self, limit: u32) -> Self {
        self.instruction_limit = limit;
        self
    }

    /// Allows Lua's `print` function, intended for explicit interactive scripts.
    /// Policy hooks disable it so they cannot corrupt command output.
    pub fn with_print(mut self, allow: bool) -> Self {
        self.allow_print = allow;
        self
    }

    /// Changes the per-run Lua VM memory limit in bytes.
    ///
    /// [`Self::run`] rejects limits outside `1..=isize::MAX`.
    pub fn with_memory_limit(mut self, limit: usize) -> Self {
        self.memory_limit = limit;
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn script(&self) -> &str {
        &self.script
    }

    pub fn run(&self, store: &Store) -> Result<Vec<PolicyDiagnostic>, PolicyError> {
        self.run_with_input(store, None)
    }

    /// Runs the policy with the supplied JSON data available as `reqif.data`.
    ///
    /// # Errors
    ///
    /// Returns an error if the JSON is invalid or if the policy fails to run.
    pub fn run_with_json(
        &self,
        store: &Store,
        json: &str,
    ) -> Result<Vec<PolicyDiagnostic>, PolicyError> {
        self.run_with_input(store, Some(json))
    }

    fn run_with_input(
        &self,
        store: &Store,
        json: Option<&str>,
    ) -> Result<Vec<PolicyDiagnostic>, PolicyError> {
        self.run_inner(store, json).map_err(|source| PolicyError {
            script_name: self.name.clone(),
            source,
        })
    }

    fn run_inner(&self, store: &Store, json: Option<&str>) -> mlua::Result<Vec<PolicyDiagnostic>> {
        if self.memory_limit == 0 {
            return Err(LuaError::runtime("policy memory limit must be nonzero"));
        }
        // mlua stores the allocator limit as a signed size.
        if isize::try_from(self.memory_limit).is_err() {
            return Err(LuaError::runtime(format!(
                "policy memory limit must be at most {} bytes",
                isize::MAX
            )));
        }
        if self.instruction_limit == 0 {
            return Err(LuaError::runtime(
                "policy instruction limit must be nonzero",
            ));
        }

        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::UTF8 | StdLib::MATH,
            LuaOptions::default(),
        )?;
        lua.set_memory_limit(self.memory_limit)?;
        restrict_globals(&lua)?;
        if !self.allow_print {
            lua.globals().set("print", LuaValue::Nil)?;
        }

        let data = Rc::new(PolicyData::from_store(store));
        let diagnostics = Rc::new(RefCell::new(Vec::new()));
        let api = install_api(&lua, data, Rc::clone(&diagnostics))?;
        if let Some(json) = json {
            let value: serde_json::Value =
                serde_json::from_str(json).map_err(LuaError::external)?;
            let array_metatable = lua.create_table()?;
            array_metatable.set("__metatable", "json-array")?;
            api.set("data", json_value(&lua, &value, &array_metatable)?)?;
        }
        lua.globals().set("reqif", api)?;

        let budget = Rc::new(InstructionBudget {
            limit: self.instruction_limit,
            sampled: Cell::new(0),
        });
        let hook_budget = Rc::clone(&budget);
        lua.set_hook(
            HookTriggers::new().every_nth_instruction(HOOK_INTERVAL),
            move |_, _| hook_budget.sample().map(|()| VmState::Continue),
        )?;

        let execution = lua.load(&self.script).set_name(&self.name).exec();
        lua.remove_hook();
        budget.finish(execution)?;
        let result = diagnostics.borrow().clone();
        Ok(result)
    }
}

struct InstructionBudget {
    limit: u32,
    sampled: Cell<u64>,
}

impl InstructionBudget {
    fn sample(&self) -> mlua::Result<()> {
        self.sampled
            .set(self.sampled.get().saturating_add(u64::from(HOOK_INTERVAL)));
        self.check()
    }

    fn finish(&self, execution: mlua::Result<()>) -> mlua::Result<()> {
        // A successful Lua return does not clear an earlier exhausted sample.
        self.check().and(execution)
    }

    fn check(&self) -> mlua::Result<()> {
        if self.sampled.get() > u64::from(self.limit) {
            return Err(LuaError::runtime("policy instruction limit exceeded"));
        }
        Ok(())
    }
}

#[derive(Clone)]
enum SnapshotValue {
    String(String),
    Boolean(bool),
    Integer(i64),
    Number(f64),
    Enumeration(Vec<String>),
}

#[derive(Clone)]
struct Snapshot {
    id: String,
    kind: &'static str,
    type_id: Option<String>,
    source: Option<String>,
    target: Option<String>,
    long_name: Option<String>,
    description: Option<String>,
    last_change: Option<String>,
    alternative_ids: Vec<String>,
    values: BTreeMap<String, SnapshotValue>,
}

struct PolicyData {
    entities: BTreeMap<String, Snapshot>,
    objects: Vec<String>,
    relations: Vec<String>,
    locations: BTreeMap<String, Location>,
}

impl PolicyData {
    fn from_store(store: &Store) -> Self {
        let mut entities = BTreeMap::new();
        let mut objects = Vec::new();
        let mut relations = Vec::new();
        let mut locations = BTreeMap::new();

        for (node_id, node) in store.nodes() {
            let Some(id) = node.string(AttributeKind::Identifier) else {
                continue;
            };
            if store.find(id) != Some(node_id) {
                continue;
            }
            locations.insert(id.to_owned(), node.location().clone());
            let kind = node.kind();
            let snapshot = snapshot(store, node, id);
            if kind == Kind::SpecObject {
                objects.push(id.to_owned());
            } else if kind == Kind::SpecRelation {
                relations.push(id.to_owned());
            }
            entities.insert(id.to_owned(), snapshot);
        }

        Self {
            entities,
            objects,
            relations,
            locations,
        }
    }
}

fn snapshot(store: &Store, node: &Node, id: &str) -> Snapshot {
    Snapshot {
        id: id.to_owned(),
        kind: kind_name(node.kind()),
        type_id: reference_id(store, node, Role::Type),
        source: reference_id(store, node, Role::Source),
        target: reference_id(store, node, Role::Target),
        long_name: node.string(AttributeKind::LongName).map(str::to_owned),
        description: node.string(AttributeKind::Description).map(str::to_owned),
        last_change: node.string(AttributeKind::LastChange).map(str::to_owned),
        alternative_ids: node
            .children()
            .iter()
            .filter(|child| child.role == Role::AlternativeId)
            .filter_map(|child| store.node(child.node))
            .filter_map(|alternative| alternative.string(AttributeKind::Identifier))
            .map(str::to_owned)
            .collect(),
        values: node
            .children()
            .iter()
            .filter(|child| child.role == Role::Values)
            .filter_map(|child| {
                let value = store.node(child.node)?;
                let definition = value.reference(Role::Definition)?;
                let definition = store.node(definition)?;
                let definition_id = definition.string(AttributeKind::Identifier)?;
                snapshot_value(store, value).map(|value| (definition_id.to_owned(), value))
            })
            .collect(),
    }
}

fn reference_id(store: &Store, node: &Node, role: Role) -> Option<String> {
    node.reference(role)
        .and_then(|id| store.node(id))
        .and_then(|node| node.string(AttributeKind::Identifier))
        .map(str::to_owned)
}

fn snapshot_value(store: &Store, node: &Node) -> Option<SnapshotValue> {
    if node.kind() == Kind::AttributeValueEnumeration {
        return Some(SnapshotValue::Enumeration(
            node.references()
                .iter()
                .filter(|reference| reference.role == Role::Values)
                .map(|reference| reference.identifier.clone())
                .collect(),
        ));
    }
    if node.kind() == Kind::AttributeValueXhtml {
        let content = node
            .children()
            .iter()
            .find(|child| child.role == Role::TheValue)
            .and_then(|child| store.node(child.node))?
            .payloads()
            .iter()
            .find(|payload| payload.kind == PayloadKind::Xhtml)?
            .content
            .clone();
        return Some(SnapshotValue::String(content));
    }
    match node.attribute(AttributeKind::TheValue)? {
        Value::String(value) | Value::DateTime(value) => {
            Some(SnapshotValue::String(value.to_string()))
        }
        Value::Boolean(value) => Some(SnapshotValue::Boolean(*value)),
        Value::Integer(value) => Some(SnapshotValue::Integer(*value)),
        Value::Float(value) => Some(SnapshotValue::Number(*value)),
    }
}

fn install_api(
    lua: &Lua,
    data: Rc<PolicyData>,
    diagnostics: Rc<RefCell<Vec<PolicyDiagnostic>>>,
) -> mlua::Result<Table> {
    let reqif = lua.create_table()?;
    reqif.set("api_version", 1)?;
    reqif.set("regex", regex_compiler(lua)?)?;

    let query_data = Rc::clone(&data);
    reqif.set(
        "objects",
        lua.create_function(move |lua, type_id: Option<String>| {
            snapshot_list(lua, &query_data, &query_data.objects, type_id.as_deref())
        })?,
    )?;

    let query_data = Rc::clone(&data);
    reqif.set(
        "relations",
        lua.create_function(move |lua, type_id: Option<String>| {
            snapshot_list(lua, &query_data, &query_data.relations, type_id.as_deref())
        })?,
    )?;

    let query_data = Rc::clone(&data);
    reqif.set(
        "find",
        lua.create_function(move |lua, id: String| match query_data.entities.get(&id) {
            Some(snapshot) => Ok(LuaValue::Table(snapshot_table(lua, snapshot)?)),
            None => Ok(LuaValue::Nil),
        })?,
    )?;

    let query_data = Rc::clone(&data);
    reqif.set(
        "value",
        lua.create_function(move |lua, (entity, definition): (LuaValue, String)| {
            let id = entity_id(entity)?;
            let Some(snapshot) = query_data.entities.get(&id) else {
                return Ok(LuaValue::Nil);
            };
            match snapshot.values.get(&definition) {
                Some(value) => lua_value(lua, value),
                None => Ok(LuaValue::Nil),
            }
        })?,
    )?;

    for (name, incoming) in [("incoming", true), ("outgoing", false)] {
        let query_data = Rc::clone(&data);
        reqif.set(
            name,
            lua.create_function(move |lua, (id, relation_type): (String, Option<String>)| {
                if !query_data.locations.contains_key(&id) {
                    return Err(LuaError::runtime(format!(
                        "unknown ReqIF identifier {id:?}"
                    )));
                }
                let ids: Vec<_> = query_data
                    .relations
                    .iter()
                    .filter(|relation_id| {
                        let relation = &query_data.entities[*relation_id];
                        relation_type
                            .as_deref()
                            .is_none_or(|expected| relation.type_id.as_deref() == Some(expected))
                            && if incoming {
                                relation.target.as_deref() == Some(&id)
                            } else {
                                relation.source.as_deref() == Some(&id)
                            }
                    })
                    .cloned()
                    .collect();
                snapshot_list(lua, &query_data, &ids, None)
            })?,
        )?;
    }

    let report_data = Rc::clone(&data);
    reqif.set(
        "report",
        lua.create_function(move |_, report: Table| {
            validate_report_fields(&report)?;
            let severity = match required_string(&report, "severity")?.as_str() {
                "error" => Severity::Error,
                "warning" => Severity::Warning,
                value => {
                    return Err(LuaError::runtime(format!(
                        "report severity must be \"error\" or \"warning\", got {value:?}"
                    )));
                }
            };
            let rule = required_string(&report, "rule")?;
            let message = required_string(&report, "message")?;
            let subject = optional_id(report.get("subject")?)?;
            let related_ids = id_list(report.get("related")?)?;
            let location = subject
                .as_deref()
                .map(|id| report_location(&report_data, id))
                .transpose()?;
            let related = related_ids
                .iter()
                .map(|id| report_location(&report_data, id))
                .collect::<mlua::Result<_>>()?;
            diagnostics.borrow_mut().push(PolicyDiagnostic {
                severity,
                rule,
                message,
                subject,
                location,
                related,
            });
            Ok(())
        })?,
    )?;

    Ok(reqif)
}

fn regex_compiler(lua: &Lua) -> mlua::Result<mlua::Function> {
    // Compiled expressions live outside the VM allocator. Bound both the
    // number of compilations and the size of each automaton and search cache.
    const MAX_COMPILATIONS: u32 = 128;
    const MAX_PATTERN_BYTES: usize = 1024;
    const REGEX_SIZE_LIMIT: usize = 64 * 1024;

    let compilations = Cell::new(0);
    lua.create_function(move |lua, pattern: String| {
        if pattern.len() > MAX_PATTERN_BYTES {
            return Err(LuaError::runtime("policy regex pattern is too long"));
        }
        if compilations.get() >= MAX_COMPILATIONS {
            return Err(LuaError::runtime("policy regex compilation limit exceeded"));
        }
        compilations.set(compilations.get() + 1);
        let regex = RegexBuilder::new(&pattern)
            .size_limit(REGEX_SIZE_LIMIT)
            .dfa_size_limit(REGEX_SIZE_LIMIT)
            .build()
            .map_err(LuaError::external)?;
        lua.create_function(move |_, text: mlua::String| Ok(regex.is_match(&text.to_str()?)))
    })
}

fn json_value(
    lua: &Lua,
    value: &serde_json::Value,
    array_metatable: &Table,
) -> mlua::Result<LuaValue> {
    use serde_json::Value as Json;

    Ok(match value {
        Json::Null => LuaValue::NULL,
        Json::Bool(value) => LuaValue::Boolean(*value),
        Json::String(value) => LuaValue::String(lua.create_string(value)?),
        Json::Number(value) => {
            if let Some(value) = value.as_i64() {
                LuaValue::Integer(value)
            } else {
                LuaValue::Number(value.as_f64().ok_or_else(|| {
                    LuaError::runtime("JSON number is outside Lua's numeric range")
                })?)
            }
        }
        Json::Array(values) => {
            let table = lua.create_table_with_capacity(values.len(), 0)?;
            table.set_metatable(Some(array_metatable.clone()))?;
            for (index, value) in values.iter().enumerate() {
                table.raw_set(index + 1, json_value(lua, value, array_metatable)?)?;
            }
            LuaValue::Table(table)
        }
        Json::Object(values) => {
            let table = lua.create_table_with_capacity(0, values.len())?;
            for (key, value) in values {
                table.raw_set(key.as_str(), json_value(lua, value, array_metatable)?)?;
            }
            LuaValue::Table(table)
        }
    })
}

fn snapshot_list(
    lua: &Lua,
    data: &PolicyData,
    ids: &[String],
    type_id: Option<&str>,
) -> mlua::Result<Table> {
    let result = lua.create_table()?;
    let mut index = 1;
    for id in ids {
        let snapshot = &data.entities[id];
        if type_id.is_some_and(|expected| snapshot.type_id.as_deref() != Some(expected)) {
            continue;
        }
        result.set(index, snapshot_table(lua, snapshot)?)?;
        index += 1;
    }
    Ok(result)
}

fn snapshot_table(lua: &Lua, snapshot: &Snapshot) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    table.set("id", snapshot.id.as_str())?;
    table.set("kind", snapshot.kind)?;
    set_optional(&table, "type", snapshot.type_id.as_deref())?;
    set_optional(&table, "source", snapshot.source.as_deref())?;
    set_optional(&table, "target", snapshot.target.as_deref())?;
    set_optional(&table, "long_name", snapshot.long_name.as_deref())?;
    set_optional(&table, "description", snapshot.description.as_deref())?;
    set_optional(&table, "last_change", snapshot.last_change.as_deref())?;
    let alternative_ids = lua.create_table()?;
    for (index, alternative_id) in snapshot.alternative_ids.iter().enumerate() {
        alternative_ids.set(index + 1, alternative_id.as_str())?;
    }
    table.set("alternative_ids", alternative_ids)?;
    let values = lua.create_table()?;
    for (definition, value) in &snapshot.values {
        values.set(definition.as_str(), lua_value(lua, value)?)?;
    }
    table.set("values", values)?;
    Ok(table)
}

fn lua_value(lua: &Lua, value: &SnapshotValue) -> mlua::Result<LuaValue> {
    Ok(match value {
        SnapshotValue::String(value) => LuaValue::String(lua.create_string(value)?),
        SnapshotValue::Boolean(value) => LuaValue::Boolean(*value),
        SnapshotValue::Integer(value) => LuaValue::Integer(*value),
        SnapshotValue::Number(value) => LuaValue::Number(*value),
        SnapshotValue::Enumeration(values) => {
            let table = lua.create_table()?;
            for (index, value) in values.iter().enumerate() {
                table.set(index + 1, value.as_str())?;
            }
            LuaValue::Table(table)
        }
    })
}

fn entity_id(value: LuaValue) -> mlua::Result<String> {
    match value {
        LuaValue::String(value) => Ok(value.to_str()?.to_owned()),
        LuaValue::Table(value) => required_string(&value, "id"),
        _ => Err(LuaError::runtime("expected a ReqIF snapshot or identifier")),
    }
}

fn optional_id(value: LuaValue) -> mlua::Result<Option<String>> {
    match value {
        LuaValue::Nil => Ok(None),
        value => entity_id(value).map(Some),
    }
}

fn id_list(value: LuaValue) -> mlua::Result<Vec<String>> {
    match value {
        LuaValue::Nil => Ok(Vec::new()),
        LuaValue::String(value) => Ok(vec![value.to_str()?.to_owned()]),
        LuaValue::Table(table) => {
            let dense_array_error =
                || LuaError::runtime("report related must be a dense array of identifiers");
            let mut count = 0;
            let mut last_index = 0;
            for pair in table.pairs::<LuaValue, LuaValue>() {
                let (key, _) = pair?;
                match key {
                    LuaValue::Integer(index) if index > 0 => {
                        count += 1;
                        last_index = last_index.max(index);
                    }
                    _ => return Err(dense_array_error()),
                }
            }
            // Distinct positive indices are contiguous exactly when their maximum is their count.
            if last_index != count {
                return Err(dense_array_error());
            }
            (1..=count)
                .map(|index| entity_id(table.raw_get(index)?))
                .collect()
        }
        _ => Err(LuaError::runtime(
            "report related must be an identifier or an array of identifiers",
        )),
    }
}

fn validate_report_fields(report: &Table) -> mlua::Result<()> {
    for pair in report.clone().pairs::<LuaValue, LuaValue>() {
        let (key, _) = pair?;
        let LuaValue::String(key) = key else {
            return Err(LuaError::runtime("report field names must be strings"));
        };
        let key = key.to_str()?;
        if !matches!(
            key.as_ref(),
            "severity" | "rule" | "subject" | "message" | "related"
        ) {
            return Err(LuaError::runtime(format!("unknown report field {key:?}")));
        }
    }
    Ok(())
}

fn required_string(table: &Table, field: &str) -> mlua::Result<String> {
    let string_error = || LuaError::runtime(format!("report {field} must be a string"));
    let LuaValue::String(value) = table.get(field).map_err(|_| string_error())? else {
        return Err(string_error());
    };
    let value = value.to_str().map_err(|_| string_error())?;
    if value.is_empty() {
        return Err(LuaError::runtime(format!(
            "report {field} must not be empty"
        )));
    }
    Ok(value.to_owned())
}

fn report_location(data: &PolicyData, id: &str) -> mlua::Result<Location> {
    data.locations
        .get(id)
        .cloned()
        .ok_or_else(|| LuaError::runtime(format!("unknown report identifier {id:?}")))
}

fn set_optional(table: &Table, key: &str, value: Option<&str>) -> mlua::Result<()> {
    if let Some(value) = value {
        table.set(key, value)?;
    }
    Ok(())
}

fn restrict_globals(lua: &Lua) -> mlua::Result<()> {
    let globals = lua.globals();
    for name in [
        "io", "os", "package", "debug", "require", "load", "dofile", "loadfile",
    ] {
        globals.set(name, LuaValue::Nil)?;
    }
    Ok(())
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Header => "header",
        Kind::SpecObject => "spec-object",
        Kind::SpecRelation => "spec-relation",
        Kind::SpecObjectType => "spec-object-type",
        Kind::SpecRelationType => "spec-relation-type",
        Kind::Specification => "specification",
        Kind::SpecificationType => "specification-type",
        Kind::RelationGroup => "relation-group",
        Kind::RelationGroupType => "relation-group-type",
        Kind::DatatypeDefinitionBoolean => "datatype-boolean",
        Kind::DatatypeDefinitionDate => "datatype-date",
        Kind::DatatypeDefinitionInteger => "datatype-integer",
        Kind::DatatypeDefinitionReal => "datatype-real",
        Kind::DatatypeDefinitionString => "datatype-string",
        Kind::DatatypeDefinitionXhtml => "datatype-xhtml",
        Kind::DatatypeDefinitionEnumeration => "datatype-enumeration",
        Kind::EnumValue => "enumeration-value",
        Kind::AttributeDefinitionBoolean => "attribute-definition-boolean",
        Kind::AttributeDefinitionDate => "attribute-definition-date",
        Kind::AttributeDefinitionInteger => "attribute-definition-integer",
        Kind::AttributeDefinitionReal => "attribute-definition-real",
        Kind::AttributeDefinitionString => "attribute-definition-string",
        Kind::AttributeDefinitionXhtml => "attribute-definition-xhtml",
        Kind::AttributeDefinitionEnumeration => "attribute-definition-enumeration",
        Kind::SpecHierarchy => "spec-hierarchy",
        Kind::AlternativeId => "alternative-id",
        _ => "reqif-node",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_exceed_the_maximum_instruction_limit_without_wrapping() {
        let limit = u64::from(u32::MAX);
        let interval = u64::from(HOOK_INTERVAL);
        let last_allowed_sample = limit - (limit % interval);
        let budget = InstructionBudget {
            limit: u32::MAX,
            sampled: Cell::new(last_allowed_sample - interval),
        };

        assert!(budget.sample().is_ok());
        assert_eq!(budget.sampled.get(), last_allowed_sample);
        assert!(budget.sample().is_err());
        assert_eq!(budget.sampled.get(), last_allowed_sample + interval);
    }

    #[test]
    fn completed_execution_retains_sampled_exhaustion() {
        let budget = InstructionBudget {
            limit: HOOK_INTERVAL,
            sampled: Cell::new(0),
        };

        assert!(budget.sample().is_ok());
        assert!(budget.finish(Ok(())).is_ok());

        assert!(budget.sample().is_err());
        let error = budget.finish(Ok(())).unwrap_err();
        assert!(error.to_string().contains("instruction limit exceeded"));
    }
}
