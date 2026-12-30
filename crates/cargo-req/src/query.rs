use std::{
    error::Error,
    fs::File,
    io::{Read, Write},
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use clap::{Args, Subcommand, ValueEnum};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, Statement, params};
use serde_json::{Value as Json, json};

use crate::snapshot::{APPLICATION_ID, SCHEMA_VERSION};

#[derive(Args)]
pub(super) struct QueryArgs {
    /// SQLite file previously written by cargo req index.
    #[arg(long, value_name = "FILE")]
    index: PathBuf,
    /// Document scope, required if the index contains multiple scopes.
    #[arg(long, value_name = "NAME")]
    document: Option<String>,
    #[command(subcommand)]
    command: QueryCommand,
}

#[derive(Subcommand)]
enum QueryCommand {
    /// List the available scopes and snapshot metadata.
    Documents,
    /// Look up one SpecObject by exact ReqIF identifier.
    Get { id: String },
    /// List SpecObjects of one exact type.
    Objects {
        #[arg(long = "type", value_name = "TYPE_ID")]
        type_id: String,
        #[arg(long, default_value = "100")]
        limit: NonZeroU32,
    },
    /// Find a SpecObject's typed links and the related objects.
    Neighbors {
        id: String,
        #[arg(long, value_enum)]
        direction: Direction,
        #[arg(long, value_name = "TYPE_ID")]
        relation_type: Option<String>,
        #[arg(long, value_name = "TYPE_ID")]
        object_type: Option<String>,
    },
    /// Traverse selected relation types with a bounded breadth-first search.
    Impact(impact::ImpactArgs),
}

#[derive(Clone, Copy, ValueEnum)]
enum Direction {
    Incoming,
    Outgoing,
}

impl Direction {
    fn endpoints(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Incoming => ("target_id", "source_id", "relations_by_target"),
            Self::Outgoing => ("source_id", "target_id", "relations_by_source"),
        }
    }
}

pub(super) fn run(args: QueryArgs, mut output: impl Write) -> Result<(), Box<dyn Error>> {
    let mut connection =
        open_snapshot(&args.index).map_err(|error| format!("{}: {error}", args.index.display()))?;
    let database = connection.transaction()?;
    let (root_path, built_at): (String, String) = database.query_row(
        "SELECT root_path, built_at FROM snapshot WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut result = json!({
        "snapshot": {"schema_version": SCHEMA_VERSION, "root_path": root_path, "built_at": built_at},
    });
    let mut statement = database.prepare("SELECT name FROM documents ORDER BY name")?;
    let documents = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    if matches!(args.command, QueryCommand::Documents) {
        if args.document.is_some() {
            return Err("documents lists all scopes; omit --document".into());
        }
        result["documents"] = json!(documents);
    } else {
        let document = select_document(&documents, args.document.as_deref())?;
        result["document"] = json!(document);
        match args.command {
            QueryCommand::Get { id } => result["object"] = object(&database, document, &id)?,
            QueryCommand::Objects { type_id, limit } => {
                let mut objects = objects(&database, document, &type_id, limit.get())?;
                let complete = objects.len() <= limit.get() as usize;
                if !complete {
                    objects.pop();
                }
                result["objects"] = json!(objects);
                result["complete"] = json!(complete);
            }
            QueryCommand::Neighbors {
                id,
                direction,
                relation_type,
                object_type,
            } => {
                result["object"] = object(&database, document, &id)?;
                result["neighbors"] = json!(neighbors(
                    &database,
                    document,
                    &id,
                    direction,
                    relation_type.as_deref(),
                    object_type.as_deref(),
                )?);
            }
            QueryCommand::Impact(args) => {
                result["object"] = object(&database, document, &args.id)?;
                let impact = impact::trace(&database, document, args)?;
                result["affected"] = json!(impact.affected);
                result["complete"] = json!(impact.truncated_by.is_none());
                result["truncated_by"] = json!(impact.truncated_by);
            }
            QueryCommand::Documents => unreachable!("documents does not select a scope"),
        }
    }
    serde_json::to_writer(&mut output, &result)?;
    writeln!(output)?;
    output.flush()?;
    Ok(())
}

fn open_snapshot(path: &Path) -> Result<Connection, Box<dyn Error>> {
    // Refuse WAL databases before opening SQLite, so even a read-only query
    // cannot create or change WAL sidecars. Published snapshots use rollback mode.
    let mut header = [0; 100];
    File::open(path)?.read_exact(&mut header)?;
    if &header[..16] != b"SQLite format 3\0" || header[68..72] != APPLICATION_ID.to_be_bytes() {
        return Err("not a ReqIF index".into());
    }
    if header[18..20] != [1, 1] {
        return Err(
            "index is not in rollback journal mode; rebuild it with cargo req index".into(),
        );
    }
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.pragma_update(None, "trusted_schema", false)?;
    let version =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))?;
    if version != SCHEMA_VERSION {
        return Err(
            format!("unsupported ReqIF index schema {version}; expected {SCHEMA_VERSION}").into(),
        );
    }
    Ok(connection)
}

fn select_document<'a>(
    documents: &'a [String],
    wanted: Option<&str>,
) -> Result<&'a str, Box<dyn Error>> {
    if let Some(wanted) = wanted {
        return documents
            .iter()
            .find(|name| name.as_str() == wanted)
            .map(String::as_str)
            .ok_or_else(|| format!("unknown document {wanted:?}").into());
    }
    match documents {
        [document] => Ok(document),
        [] => Err("index has no document scopes".into()),
        _ => Err("multiple documents in index; select one with --document or list them with query ... documents".into()),
    }
}

const RECORD_COLUMNS: [&str; 12] = [
    "id",
    "type_id",
    "long_name",
    "description",
    "last_change",
    "values_json",
    "source_path",
    "source_line",
    "source_column",
    "byte_start",
    "byte_end",
    "alternative_id",
];

fn record_columns(table: &str) -> String {
    RECORD_COLUMNS
        .map(|column| format!("{table}.{column}"))
        .join(", ")
}

fn record(row: &Row<'_>, offset: usize) -> rusqlite::Result<Json> {
    let column = offset + 5;
    let values: Json = serde_json::from_str(&row.get::<_, String>(column)?).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            column,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })?;
    let path: Option<String> = row.get(offset + 6)?;
    let byte_start: Option<i64> = row.get(offset + 9)?;
    let source = if path.is_some() || byte_start.is_some() {
        json!({
            "path": path, "line": row.get::<_, Option<i64>>(offset + 7)?,
            "column": row.get::<_, Option<i64>>(offset + 8)?,
            "byte_start": byte_start, "byte_end": row.get::<_, Option<i64>>(offset + 10)?,
        })
    } else {
        Json::Null
    };
    Ok(json!({
        "id": row.get::<_, String>(offset)?,
        "type_id": row.get::<_, String>(offset + 1)?,
        "long_name": row.get::<_, Option<String>>(offset + 2)?,
        "description": row.get::<_, Option<String>>(offset + 3)?,
        "last_change": row.get::<_, String>(offset + 4)?,
        "values": values,
        "source": source,
        "alternative_id": row.get::<_, Option<String>>(offset + 11)?,
    }))
}

fn object(database: &Connection, document: &str, id: &str) -> Result<Json, Box<dyn Error>> {
    read_object(&mut object_query(database)?, document, id)
}

fn object_query(database: &Connection) -> rusqlite::Result<Statement<'_>> {
    let sql = format!(
        "SELECT {} FROM objects o WHERE o.document = ?1 AND o.id = ?2",
        record_columns("o")
    );
    database.prepare(&sql)
}

fn read_object(
    statement: &mut Statement<'_>,
    document: &str,
    id: &str,
) -> Result<Json, Box<dyn Error>> {
    statement
        .query_row(params![document, id], |row| record(row, 0))
        .optional()?
        .ok_or_else(|| format!("unknown object {id:?} in document {document:?}").into())
}

fn objects(
    database: &Connection,
    document: &str,
    type_id: &str,
    limit: u32,
) -> rusqlite::Result<Vec<Json>> {
    let sql = format!(
        "SELECT {} FROM objects o WHERE o.document = ?1 AND o.type_id = ?2 ORDER BY o.id LIMIT ?3",
        record_columns("o"),
    );
    database
        .prepare(&sql)?
        .query_map(params![document, type_id, i64::from(limit) + 1], |row| {
            record(row, 0)
        })?
        .collect()
}

fn neighbors(
    database: &Connection,
    document: &str,
    id: &str,
    direction: Direction,
    relation_type: Option<&str>,
    object_type: Option<&str>,
) -> rusqlite::Result<Vec<Json>> {
    let (origin, other, index) = direction.endpoints();
    // Prefer a small endpoint lookup over scanning the document in relation-ID order.
    let sql = format!(
        "SELECT r.source_id, r.target_id, {}, {}
         FROM relations r INDEXED BY {index}
         JOIN objects o ON o.document = r.document AND o.id = r.{other}
         WHERE r.document = ?1 AND r.{origin} = ?2
           AND (?3 IS NULL OR r.type_id = ?3) AND (?4 IS NULL OR o.type_id = ?4)
         ORDER BY r.id",
        record_columns("r"),
        record_columns("o"),
    );
    database
        .prepare(&sql)?
        .query_map(params![document, id, relation_type, object_type], |row| {
            let mut relation = record(row, 2)?;
            relation["source_id"] = json!(row.get::<_, String>(0)?);
            relation["target_id"] = json!(row.get::<_, String>(1)?);
            let object = record(row, 2 + RECORD_COLUMNS.len())?;
            Ok(json!({"relation": relation, "object": object}))
        })?
        .collect()
}
mod impact;
