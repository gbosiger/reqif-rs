#!/usr/bin/env python3
import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import time


FIELDS = (
    ("text", "string"), ("details", "xhtml"), ("critical", "boolean"),
    ("priority", "integer"), ("coverage", "real"), ("deadline", "date"),
    ("status", "enumeration"),
)


def quote(value):
    return json.dumps(value, ensure_ascii=False)


def flow(mapping, is_toml):
    separator = " = " if is_toml else ": "
    return "{" + ", ".join(key + separator + value for key, value in mapping.items()) + "}"


def schema():
    lines = ["[reqif.defaults]", 'title = "Mixed-format systems requirements"']
    for key, kind in FIELDS:
        lines += ["[[reqif.datatype]]", f'id = "DT-{key}"', f'kind = "{kind}"']
        if kind == "enumeration":
            lines += ['specified_values = [{id = "OPEN", key = 1, other_content = ""}, '
                      '{id = "DONE", key = 2, other_content = ""}]']
    for key, kind in FIELDS:
        lines += ["[[reqif.attribute-definition]]", f'id = "AD-{key}"', f'key = "{key}"',
                  f'datatype = "DT-{key}"']
        if kind == "enumeration":
            lines += ["multi_valued = false"]
    lines += ["[[reqif.attribute-definition]]", 'id = "AD-reason"', 'key = "reason"',
              'datatype = "DT-text"', "[[reqif.spec-object-type]]", 'id = "SOT-REQ"',
              "attributes = [" + ", ".join(quote("AD-" + key) for key, _ in FIELDS) + "]",
              "[[reqif.spec-relation-type]]", 'id = "SRT-TRACE"', 'attributes = ["AD-reason"]']
    return "\n".join(lines) + "\n"


def generate(root, size, shard_count):
    root.mkdir(exist_ok=True)
    paths = [root / "00-types.toml"]
    paths[0].write_text(schema())
    formats = ["toml"] * shard_count + ["yaml"] * 2 + ["md"] * 2 + ["rs"] * 2
    for shard, extension in enumerate(formats):
        rich = extension == "toml"
        count = size * 8 // shard_count if rich else size // 4
        is_toml = extension in ("toml", "rs")
        object_rows = []
        relation_rows = []
        identifiers = []
        for index in range(count):
            identifier = f"REQ-{shard:02d}-{index:05d}"
            identifiers.append(identifier)
            text = (f"Subsystem {shard:02d} reports nominal value {index:05d} to the operator; "
                    "the result shall stay within the configured operating tolerance.")
            attrs = {"text": quote(text), "critical": str(index % 3 == 0).lower(),
                     "priority": str(index % 5 + 1)}
            if rich:
                attrs.update(details=quote(f"<p>Measure <strong>café {index}</strong> "
                                            "&amp; display tolerance.</p>"),
                             coverage=f"0.{index % 10}5", deadline=quote("2026-07-31T12:00:00Z"),
                             status='["OPEN"]' if index % 4 else '["DONE"]')
            object_rows.append({"id": quote(identifier), "type": '"SOT-REQ"',
                                "values": flow(attrs, is_toml)})
            relation_rows.append({"id": quote(f"TRACE-{shard:02d}-{index:05d}"), "type": '"SRT-TRACE"',
                                  "source": quote(identifier),
                                  "target": quote(f"REQ-{(shard + 1) % shard_count:02d}-{index:05d}"),
                                  "values": flow({"reason": '"Cross-subsystem verification"'}, is_toml)})

        children = "[" + ", ".join(map(quote, identifiers)) + "]"
        specification = {"id": quote(f"SPEC-{shard:02d}"), "children": children}
        path = root / f"{shard + 1:02d}-requirements.{extension}"
        paths.append(path)
        if extension == "toml":
            text = "".join(f"[[reqif.{family}]]\n" +
                           "".join(f"{key} = {value}\n" for key, value in row.items())
                           for family, rows in (("spec-object", object_rows),
                                                ("spec-relation", relation_rows),
                                                ("specification", [specification])) for row in rows)
        elif extension == "yaml":
            text = "reqif:\n" + "".join(f"  {family}:\n" +
                                        "".join(f"    - {flow(row, False)}\n" for row in rows)
                                        for family, rows in (("spec-object", object_rows),
                                                             ("spec-relation", relation_rows),
                                                             ("specification", [specification])))
        elif extension == "md":
            text = "# Subsystem design\n\n" + "".join(
                f"```{{{fence}}}\n" + "".join(f"{key}: {value}\n" for key, value in row.items()) +
                "```\n\n"
                for fence, rows in (("reqif-spec", object_rows), ("reqif-relation", relation_rows),
                                    ("reqif-specification", [specification])) for row in rows)
        else:
            text = "".join(f"/// ```{fence}\n" +
                           "".join(f"/// {key} = {value}\n" for key, value in row.items()) +
                           f"/// ```\nfn {prefix}_{shard}_{index}() {{}}\n\n"
                           for fence, prefix, rows in (
                               ("reqif-spec", "requirement", object_rows),
                               ("reqif-relation", "trace", relation_rows),
                               ("reqif-specification", "specification", [specification]))
                           for index, row in enumerate(rows))
        path.write_text(text, encoding="utf-8")
    return paths


def run(binary, command, paths, output, workers):
    args = [binary, str(workers), command]
    if output is not None:
        args.append(output)
    start = time.perf_counter()
    with subprocess.Popen([*args, *paths], stdout=subprocess.PIPE, text=True) as process:
        _, status, usage = os.wait4(process.pid, 0)
        elapsed = (time.perf_counter() - start) * 1000
        process.returncode = os.waitstatus_to_exitcode(status)
        values = process.stdout.read().strip().split(",")
        if process.returncode:
            raise RuntimeError(f"benchmark exited {process.returncode}")
    return [*values, f"{elapsed:.3f}", f"{usage.ru_maxrss / 1024:.2f}"]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--size", type=int, required=True, help="objects per TOML file with 8 shards")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--shards", type=int, choices=[4, 8, 16, 32], default=8)
    parser.add_argument("--binary", type=Path, default=Path(__file__).with_name("bench"))
    parser.add_argument("--comparison", action="store_true", help="compare check, split join and buffered export")
    parser.add_argument("--dest", type=Path, required=True)
    args = parser.parse_args()
    paths = generate(args.dest, args.size, args.shards)
    print("input_bytes", {ext: sum(path.stat().st_size for path in paths if path.suffix == ext)
                          for ext in (".toml", ".yaml", ".md", ".rs")}, "files", len(paths),
          "jobs", args.jobs, flush=True)
    rows = []
    columns = ["load_ms", "join_ms", "export_ms", "nodes", "objects", "relations",
               "xml_bytes", "child_ms", "peak_MiB"]
    print(",".join(["trial", "stage", *columns]), flush=True)
    output = args.dest / "result.reqif"
    edited = paths[1]
    original = edited.read_bytes()
    changed = original.replace(b"nominal value", b"updated value", 1)
    assert changed != original and len(changed) == len(original)
    compare = {}
    for trial in range(1, args.runs + 1):
        if trial != 1:
            edited.write_bytes(original)
        stages = [("initial", "check"), ("unchanged", "check"), ("one-edit", "check"),
                  ("buffered", "export")]
        stages.extend([("split", "split")] if args.comparison
                      else [("direct", "direct"), ("edited-file", "parse")])
        for stage, mode in stages:
            if stage == "one-edit":
                edited.write_bytes(changed)
            is_export = mode in ("export", "direct")
            values = run(args.binary, mode, [edited] if mode == "parse" else paths,
                         output if is_export else None, args.jobs)
            if is_export:
                with output.open("rb") as xml:
                    digest = hashlib.file_digest(xml, "sha256").hexdigest()
                assert compare.setdefault("edited", digest) == digest
                output.unlink()
            print(",".join([str(trial), stage, *values]), flush=True)
            rows.append((stage, values))
    print("median", ",".join(columns), flush=True)
    for stage in dict(rows):
        values = [values for label, values in rows if label == stage]
        medians = [statistics.median(map(float, column)) for column in zip(*values)]
        print(stage, ",".join(f"{value:.2f}" for value in medians), flush=True)
    print("edited XML SHA-256:", compare["edited"], flush=True)


if __name__ == "__main__":
    main()
