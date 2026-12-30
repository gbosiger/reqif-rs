use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

use reqif_core::{
    events::Value,
    model::{
        ReqIfAssociationKind as Role, ReqIfAttributeKind as Attr, ReqIfNodeKind as Kind,
        ReqIfPayloadKind as Payload,
    },
    store::{Node, Store},
};
use rusqlite::{Connection, OpenFlags, ToSql, Transaction, params, params_from_iter};
use serde_json::{Map, Number, Value as Json, json};

pub(super) const APPLICATION_ID: i32 = i32::from_be_bytes(*b"RQIX");
pub(super) const SCHEMA_VERSION: i32 = 1;

const SCHEMA: &str = "
CREATE TABLE snapshot (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    root_path TEXT NOT NULL,
    built_at TEXT NOT NULL
) STRICT;

CREATE TABLE documents (
    name TEXT PRIMARY KEY
) STRICT;

CREATE TABLE objects (
    document TEXT NOT NULL REFERENCES documents(name),
    id TEXT NOT NULL,
    type_id TEXT NOT NULL,
    long_name TEXT,
    description TEXT,
    values_json TEXT NOT NULL,
    source_path TEXT,
    byte_start INTEGER,
    byte_end INTEGER,
    source_line INTEGER,
    source_column INTEGER,
    alternative_id TEXT,
    last_change TEXT NOT NULL,
    PRIMARY KEY (document, id)
) STRICT;

CREATE TABLE relations (
    document TEXT NOT NULL REFERENCES documents(name),
    id TEXT NOT NULL,
    type_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    target_id TEXT NOT NULL,
    long_name TEXT,
    description TEXT,
    values_json TEXT NOT NULL,
    source_path TEXT,
    byte_start INTEGER,
    byte_end INTEGER,
    source_line INTEGER,
    source_column INTEGER,
    alternative_id TEXT,
    last_change TEXT NOT NULL,
    PRIMARY KEY (document, id),
    FOREIGN KEY (document, source_id) REFERENCES objects(document, id) DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (document, target_id) REFERENCES objects(document, id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

CREATE INDEX objects_by_type ON objects (document, type_id);
CREATE INDEX relations_by_source ON relations (document, source_id);
CREATE INDEX relations_by_target ON relations (document, target_id);
";

/// Builds a complete SQLite snapshot and publishes it with an atomic replacement.
pub(super) fn write<'a>(
    output: &Path,
    root: &Path,
    documents: impl IntoIterator<Item = (&'a str, &'a Store)>,
) -> Result<(), Box<dyn Error>> {
    let root = root
        .to_str()
        .ok_or_else(|| format!("index root {} is not valid UTF-8", root.display()))?;
    check_destination(output)?;
    let parent = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staged = tempfile::NamedTempFile::new_in(parent)?.into_temp_path();
    let mut connection = Connection::open_with_flags(&staged, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    connection.pragma_update(None, "journal_mode", "DELETE")?;
    connection.pragma_update(None, "foreign_keys", true)?;

    let transaction = connection.transaction()?;
    transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
    transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    transaction.execute_batch(SCHEMA)?;
    transaction.execute(
        "INSERT INTO snapshot (id, root_path, built_at)
         VALUES (1, ?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        [root],
    )?;
    for (name, store) in documents {
        write_document(&transaction, name, store)
            .map_err(|error| format!("cannot write index document {name:?}: {error}"))?;
    }
    transaction.commit()?;
    connection.close().map_err(|(_, error)| error)?;

    if check_destination(output)? {
        staged.persist(output)?;
    } else {
        staged.persist_noclobber(output)?;
    }
    Ok(())
}

fn check_destination(output: &Path) -> Result<bool, Box<dyn Error>> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut path = output.as_os_str().to_os_string();
        path.push(suffix);
        match fs::symlink_metadata(&path) {
            Ok(_) => {
                return Err(format!(
                    "refusing to publish index while SQLite sidecar {} exists",
                    Path::new(&path).display()
                )
                .into());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", Path::new(&path).display()).into()),
        }
    }

    match fs::symlink_metadata(output) {
        Ok(metadata) if metadata.is_file() => {
            // Read only the fixed SQLite header, without opening a database on the destination.
            let mut header = [0; 100];
            let result = File::open(output).and_then(|mut file| file.read_exact(&mut header));
            match result {
                Ok(())
                    if &header[..16] == b"SQLite format 3\0"
                        && header[68..72] == APPLICATION_ID.to_be_bytes() =>
                {
                    return Ok(true);
                }
                Ok(()) => {}
                Err(error) if error.kind() != io::ErrorKind::UnexpectedEof => {
                    return Err(format!("{}: {error}", output.display()).into());
                }
                Err(_) => {}
            }
            Err(format!("refusing to overwrite non-index file {}", output.display()).into())
        }
        Ok(_) => Err(format!(
            "refusing to overwrite index destination {}: expected a regular file",
            output.display()
        )
        .into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", output.display()).into()),
    }
}

fn write_document(
    transaction: &Transaction<'_>,
    document: &str,
    store: &Store,
) -> Result<(), Box<dyn Error>> {
    transaction.execute("INSERT INTO documents (name) VALUES (?1)", [document])?;
    let mut objects = transaction.prepare(
        "INSERT INTO objects (
            document, id, type_id, long_name, description, values_json, source_path,
            byte_start, byte_end, source_line, source_column, alternative_id, last_change
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?;
    let mut relations = transaction.prepare(
        "INSERT INTO relations (
            document, id, type_id, long_name, description, values_json, source_path,
            byte_start, byte_end, source_line, source_column, alternative_id, last_change,
            source_id, target_id
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
    )?;
    let sources: BTreeMap<_, _> = store
        .sources()
        .iter()
        .map(|source| (source.path(), source))
        .collect();

    for (_, node) in store.nodes() {
        let (statement, endpoints) = match node.kind() {
            Kind::SpecObject => (&mut objects, None),
            Kind::SpecRelation => (
                &mut relations,
                Some([
                    reference_id(store, node, Role::Source)?,
                    reference_id(store, node, Role::Target)?,
                ]),
            ),
            _ => continue,
        };
        let location = node.location();
        let span = location.span.as_ref();
        let coordinates = sources
            .get(location.path.as_path())
            .zip(span)
            .and_then(|(source, span)| source.try_line_column(span.start));
        let values = values_json(store, node)?;
        let endpoints = endpoints.iter().flatten().map(|id| id as &dyn ToSql);
        statement.execute(params_from_iter(
            params![
                document,
                node.string(Attr::Identifier),
                reference_id(store, node, Role::Type)?,
                node.string(Attr::LongName),
                node.string(Attr::Description),
                values,
                location.path.to_str().filter(|path| !path.is_empty()),
                span.map(|span| i64::try_from(span.start)).transpose()?,
                span.map(|span| i64::try_from(span.end)).transpose()?,
                coordinates
                    .map(|(line, _)| i64::try_from(line))
                    .transpose()?,
                coordinates
                    .map(|(_, column)| i64::try_from(column))
                    .transpose()?,
                child(store, node, Role::AlternativeId)
                    .and_then(|alternative| alternative.string(Attr::Identifier)),
                node.string(Attr::LastChange),
            ]
            .iter()
            .copied()
            .chain(endpoints),
        ))?;
    }
    Ok(())
}

fn child<'a>(store: &'a Store, node: &Node, role: Role) -> Option<&'a Node> {
    node.children()
        .iter()
        .find(|child| child.role == role)
        .and_then(|child| store.node(child.node))
}

fn reference_id<'a>(store: &'a Store, node: &Node, role: Role) -> Result<&'a str, Box<dyn Error>> {
    node.reference(role)
        .and_then(|id| store.node(id))
        .and_then(|node| node.string(Attr::Identifier))
        .ok_or_else(|| format!("missing resolved {role:?} identifier on {:?}", node.kind()).into())
}

fn values_json(store: &Store, node: &Node) -> Result<String, Box<dyn Error>> {
    let mut values = Map::new();
    for child in node
        .children()
        .iter()
        .filter(|child| child.role == Role::Values)
    {
        let value = store
            .node(child.node)
            .ok_or("missing attribute value node")?;
        let definition_id = reference_id(store, value, Role::Definition)?;
        values.insert(definition_id.to_owned(), attribute_value(store, value)?);
    }
    Ok(serde_json::to_string(&values)?)
}

fn attribute_value(store: &Store, node: &Node) -> Result<Json, Box<dyn Error>> {
    let (kind, value) = match node.kind() {
        Kind::AttributeValueEnumeration => {
            let literals: Vec<_> = node
                .references()
                .iter()
                .filter(|reference| reference.role == Role::Values)
                .map(|reference| reference.identifier.as_str())
                .collect();
            ("enumeration", json!(literals))
        }
        Kind::AttributeValueXhtml => {
            let payload = child(store, node, Role::TheValue)
                .and_then(|content| {
                    content
                        .payloads()
                        .iter()
                        .find(|payload| payload.kind == Payload::Xhtml)
                })
                .ok_or("missing XHTML attribute value payload")?;
            ("xhtml", json!(payload.content))
        }
        _ => match node
            .attribute(Attr::TheValue)
            .ok_or("missing explicit scalar attribute value")?
        {
            Value::String(value) => ("string", json!(value)),
            Value::DateTime(value) => ("date", json!(value)),
            Value::Boolean(value) => ("boolean", json!(value)),
            Value::Integer(value) => ("integer", json!(value)),
            Value::Float(value) => (
                "real",
                Json::Number(Number::from_f64(*value).ok_or("non-finite real attribute value")?),
            ),
        },
    };
    Ok(json!({ "kind": kind, "value": value }))
}
