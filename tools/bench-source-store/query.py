"""Time fresh snapshot builds and warm read-only queries on both corpora."""

import argparse
import json
import sqlite3
import statistics
import subprocess
import time
from pathlib import Path

from bench import generate


def run(binary, cwd, args):
    start = time.perf_counter()
    result = subprocess.run(
        [binary, *args], cwd=cwd, check=True, stdout=subprocess.PIPE
    )
    return (time.perf_counter() - start) * 1000, result.stdout


def measure(binary, cwd, dest, name, scope, identifier, relation, build_args):
    index = dest / f"{name}.sqlite"
    builds = [
        run(binary, cwd, ["index", "--output", index, "--jobs", "4", *build_args])[0]
        for _ in range(5)
    ]
    query = ["query", "--index", index]
    commands = {
        "get": (["get", identifier], "object"),
        "neighbors": (
            [
                "neighbors",
                identifier,
                "--direction",
                "outgoing" if scope == "input" else "incoming",
                "--relation-type",
                relation,
            ],
            "neighbors",
        ),
    }
    results = {"corpus": name, "build_ms": round(statistics.median(builds), 2)}
    for label, (args, key) in commands.items():
        _, warm = run(binary, dest, [*query, *args])
        assert json.loads(warm)[key]
        timings = [run(binary, dest, [*query, *args])[0] for _ in range(25)]
        results[f"{label}_ms"] = round(statistics.median(timings), 2)

    conn = sqlite3.connect(index.as_uri() + "?mode=ro", uri=True)
    with conn:
        plans = {}
        plans["get"] = conn.execute(
            "EXPLAIN QUERY PLAN SELECT * FROM objects WHERE document = ? AND id = ?",
            (scope, identifier),
        ).fetchall()
        endpoint, other, index_name = (
            ("source_id", "target_id", "relations_by_source")
            if scope == "input"
            else ("target_id", "source_id", "relations_by_target")
        )
        plans["neighbors"] = conn.execute(
            f"""EXPLAIN QUERY PLAN SELECT r.*, o.* FROM relations r INDEXED BY {index_name}
            JOIN objects o ON o.document = r.document AND o.id = r.{other}
            WHERE r.document = ?1 AND r.{endpoint} = ?2
              AND (?3 IS NULL OR r.type_id = ?3) AND (?4 IS NULL OR o.type_id = ?4)
            ORDER BY r.id""",
            (scope, identifier, relation, None),
        ).fetchall()
    conn.close()
    results["plans"] = {name: [row[3] for row in plan] for name, plan in plans.items()}
    assert any(
        "SEARCH" in part and "document=? AND id=?" in part
        for part in results["plans"]["get"]
    )
    assert any(
        "SEARCH" in part and f"document=? AND {endpoint}=?" in part
        for part in results["plans"]["neighbors"]
    )
    print(json.dumps(results))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--dest", required=True, type=Path)
    args = parser.parse_args()
    binary, dest = args.binary.resolve(), args.dest.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    repo = Path(__file__).resolve().parents[2]
    measure(
        binary,
        repo,
        dest,
        "coverage-demo",
        "reqif-coverage-demo",
        "SWRS-DEMO-ADD",
        "TYPE-DEMO-IMPLEMENTS",
        ["--package", "reqif-coverage-demo"],
    )
    resources = generate(dest / "mixed-2000", 2000, 8)
    inputs = [item for path in resources for item in ("--input", path)]
    measure(
        binary, dest, dest, "mixed-2000", "input", "REQ-00-00000", "SRT-TRACE", inputs
    )


if __name__ == "__main__":
    main()
