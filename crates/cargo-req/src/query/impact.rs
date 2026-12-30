use std::{collections::HashSet, error::Error, num::NonZeroU32};

use clap::Args;
use rusqlite::{Connection, params};
use serde_json::{Value as Json, json};

use super::{Direction, object_query, read_object};

#[derive(Args)]
pub(super) struct ImpactArgs {
    pub(super) id: String,
    #[arg(long, value_enum)]
    direction: Direction,
    /// Eligible relation type; repeat to traverse more than one type.
    #[arg(long = "relation-type", required = true, value_name = "TYPE_ID")]
    relation_types: Vec<String>,
    /// Maximum number of links from the starting object.
    #[arg(long, default_value = "5")]
    max_depth: NonZeroU32,
    /// Maximum number of affected objects returned.
    #[arg(long, default_value = "100")]
    limit: NonZeroU32,
}

struct Edge {
    id: String,
    type_id: String,
    source_id: String,
    target_id: String,
}

struct Visit {
    id: String,
    depth: u32,
    via: Option<(usize, Edge)>,
}

pub(super) struct Impact {
    pub(super) affected: Vec<Json>,
    pub(super) truncated_by: Option<&'static str>,
}

pub(super) fn trace(
    database: &Connection,
    document: &str,
    args: ImpactArgs,
) -> Result<Impact, Box<dyn Error>> {
    let (origin, _, index) = args.direction.endpoints();
    let mut statement = database.prepare(&format!(
        "SELECT id, type_id, source_id, target_id FROM relations INDEXED BY {index}
         WHERE document = ?1 AND {origin} = ?2
           AND type_id IN (SELECT value FROM json_each(?3))
         ORDER BY id"
    ))?;
    let types = serde_json::to_string(&args.relation_types)?;
    let mut seen = HashSet::from([args.id.clone()]);
    // The discovery list doubles as the queue and stores a predecessor per object.
    let mut visits = vec![Visit {
        id: args.id,
        depth: 0,
        via: None,
    }];
    let mut cursor = 0;
    let mut truncated = None;
    'walk: while let Some(visit) = visits.get(cursor) {
        let depth = visit.depth;
        let mut edges = statement.query(params![document, visit.id, types])?;
        while let Some(row) = edges.next()? {
            let neighbor: String = row.get(match args.direction {
                Direction::Incoming => 2,
                Direction::Outgoing => 3,
            })?;
            if seen.contains(&neighbor) {
                continue;
            }
            // A bound only truncates when it prevents discovery of a new object.
            if depth == args.max_depth.get() {
                truncated = Some("depth");
                break 'walk;
            }
            if visits.len() - 1 == args.limit.get() as usize {
                truncated = Some("results");
                break 'walk;
            }
            seen.insert(neighbor.clone());
            visits.push(Visit {
                id: neighbor,
                depth: depth + 1,
                via: Some((
                    cursor,
                    Edge {
                        id: row.get(0)?,
                        type_id: row.get(1)?,
                        source_id: row.get(2)?,
                        target_id: row.get(3)?,
                    },
                )),
            });
        }
        cursor += 1;
    }

    let mut objects = object_query(database)?;
    let affected = visits
        .iter()
        .skip(1)
        .map(|visit| {
            let mut path = Vec::new();
            let mut step = visit;
            while let Some((parent, edge)) = &step.via {
                path.push(json!({
                    "id": edge.id, "type_id": edge.type_id,
                    "source_id": edge.source_id, "target_id": edge.target_id,
                }));
                step = &visits[*parent];
            }
            path.reverse();
            Ok::<_, Box<dyn Error>>(json!({
                "object": read_object(&mut objects, document, &visit.id)?,
                "depth": visit.depth,
                "path": path,
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Impact {
        affected,
        truncated_by: truncated,
    })
}
