"""Inventory policy.json and exercise the pinned S-Core validator callbacks."""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tomllib
from collections import Counter
from contextlib import contextmanager
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import Mock
from xml.etree import ElementTree

DEMO = Path(__file__).resolve().parent
OPTION_SECTIONS = ("mandatory_options", "optional_options")
LINK_SECTIONS = ("mandatory_links", "optional_links")
SECTIONS = OPTION_SECTIONS + LINK_SECTIONS
SAMPLES = (
    "0",
    "valid",
    "QM",
    "YES",
    "LOW",
    "rust",
    "draft",
    "proposed",
    "yes",
    "Functional",
    "AU_01_01",
    "AS_01_01",
    "v1.2",
    "https://github.com/org/repo/issues/1",
)
INVALID_SAMPLES = ("! unrelated", "first\nsecond")
GRAPH_CASES = {
    "tool_req__docs_common_attr_safety_link_check": (
        {"type": "feat_req", "safety": "QM"},
        [{"safety": "QM"}],
        {"safety": "ASIL_B"},
    ),
    "tool_req__docs_arch_link_qm_to_safety_req": (
        {"type": "logic_arc_int", "safety": "QM"},
        [{"safety": "ASIL_B"}],
        {"safety": "QM"},
    ),
    "tool_req__docs_req_arch_link_safety_to_arch": (
        {"type": "logic_arc_int", "safety": "ASIL_B", "status": "valid"},
        [{"safety": "ASIL_B", "status": "valid"}],
        {"safety": "ASIL_B", "status": "invalid"},
    ),
    "tool_req__docs_arch_link_security": (
        {"type": "logic_arc_int", "security": "YES"},
        [{"security": "YES"}],
        {"security": "NO"},
    ),
    "workproduct_aspice_40": (
        {"type": "workproduct"},
        [{"id": "stkh_req__aspice_40__iic_probe"}, {"id": "std_wp__probe"}],
        {"id": "stkh_req__unrelated"},
    ),
}


def declared_rules(policy):
    """Return one path per authored rule, before expansion of base options."""
    roots = {
        "needs_types_base_options",
        "needs_types",
        "needs_extra_links",
        "graph_checks",
        "prohibited_words_checks",
    }
    if set(policy) != roots:
        raise ValueError(f"unclassified top-level keys: {set(policy) ^ roots}")
    base = policy["needs_types_base_options"]
    if set(base) != set(OPTION_SECTIONS):
        raise ValueError(
            f"unclassified base options: {set(base) ^ set(OPTION_SECTIONS)}"
        )
    for section in OPTION_SECTIONS:
        for field in base[section]:
            yield ("needs_types_base_options", section, field)
    type_metadata = {"title", "color", "prefix", "style", "tags"}
    for directive, need_type in policy["needs_types"].items():
        extra = set(need_type).difference(SECTIONS, type_metadata, {"parts"})
        if extra:
            raise ValueError(f"unclassified {directive} fields: {extra}")
        for section in SECTIONS:
            for field in need_type[section]:
                yield ("needs_types", directive, section, field)
        if "parts" in need_type:
            yield ("needs_types", directive, "parts")
    for section in ("graph_checks", "prohibited_words_checks"):
        for rule in policy[section]:
            yield (section, rule)


@contextmanager
def expect_warnings(count, label):
    log = Mock()
    yield log
    if len(log.mock_calls) != count:
        raise AssertionError(
            f"{label}: expected {count} warning(s), got {log.mock_calls}"
        )


def id_sample(need_type):
    prefix = need_type["prefix"]
    pattern = need_type["mandatory_options"]["id"]
    return next(
        sample
        for sample in (prefix + "probe", prefix + "iso26262__probe")
        if re.match(pattern, sample)
    )


def probe_options(policy, need_type, validate_options):
    directive = need_type["directive"]
    for section in OPTION_SECTIONS:
        required = section == "mandatory_options"
        for field, pattern in need_type[section].items():
            label = f"{directive}.{section}.{field}"
            if field in policy["needs_types"][directive][section]:
                source = ("needs_types", directive, section, field)
            elif field in policy["needs_types_base_options"][section]:
                source = ("needs_types_base_options", section, field)
            elif (section, field) == ("mandatory_options", "id"):
                source = (
                    None  # The upstream loader derives this from the type's prefix.
                )
            else:
                raise ValueError(f"no declared source for {label}")
            single = {"mandatory_options": {}, "optional_options": {}}
            single[section][field] = pattern
            good = (
                id_sample(need_type)
                if field == "id"
                else next(
                    (sample for sample in SAMPLES if re.match(pattern, sample)), None
                )
            )
            if good is None:
                raise ValueError(f"no passing fixture value for {label}: {pattern!r}")
            with expect_warnings(0, label) as log:
                validate_options(log, single, {"type": directive, field: good})
            with expect_warnings(int(required), f"{label} absent") as log:
                validate_options(log, single, {"type": directive})
            with expect_warnings(int(required), f"{label} empty") as log:
                validate_options(log, single, {"type": directive, field: ""})
            bad = next(
                (sample for sample in INVALID_SAMPLES if not re.match(pattern, sample)),
                None,
            )
            if bad is not None:
                with expect_warnings(1, f"{label} invalid") as log:
                    validate_options(log, single, {"type": directive, field: bad})
            yield {
                "source": source,
                "directive": directive,
                "field": field,
                "operation": "pattern",
                "required": required,
                "pattern": pattern,
                "valid_sample": good,
                "invalid_sample": bad,
                "absent_warns": required,
            }


def probe_links(need_type, known_ids, validate_links):
    directive = need_type["directive"]
    for section in LINK_SECTIONS:
        required = section == "mandatory_links"
        for relation, allowed_types in need_type[section].items():
            label = f"{directive}.{section}.{relation}"
            single = {"mandatory_links": {}, "optional_links": {}}
            single[section][relation] = allowed_types
            good = id_sample(allowed_types[0])
            patterns = [kind["mandatory_options"]["id"] for kind in allowed_types]
            bad = next(
                (
                    sample
                    for sample in known_ids
                    if not any(re.match(p, sample) for p in patterns)
                ),
                "!not_a_need_id",
            )
            for targets, warnings in (
                ([], int(required)),
                ([good], 0),
                ([good, bad], 1),
            ):
                with expect_warnings(warnings, label) as log:
                    validate_links(log, single, {"type": directive, relation: targets})
            yield {
                "source": ("needs_types", directive, section, relation),
                "directive": directive,
                "field": relation,
                "operation": "linked-id-pattern",
                "required": required,
                "allowed_type_count": len(allowed_types),
                "valid_sample": good,
                "invalid_sample": bad,
                "empty_warns": required,
            }


def probe_id_parts(policy, model, check_id_format):
    app = SimpleNamespace(config=SimpleNamespace(needs_types=model.needs_types))
    for need_type in model.needs_types:
        directive = need_type["directive"]
        parts = need_type["parts"]
        segments = id_sample(need_type).split("__")
        segments = (segments + ["probe"] * parts)[:parts]
        good = "__".join(segments)
        too_many = f"{good}__extra"
        pattern = need_type["mandatory_options"]["id"]
        if not re.match(pattern, good):
            raise ValueError(f"{directive}: ID part fixture does not match {pattern!r}")
        for identifier, warnings in (
            (good, 0),
            ("__".join(segments[:-1]), 1),
            (too_many, 1),
        ):
            with expect_warnings(warnings, f"{directive}.parts: {identifier}") as log:
                check_id_format(app, {"type": directive, "id": identifier}, log)
        yield {
            "source": (
                ("needs_types", directive, "parts")
                if "parts" in policy["needs_types"][directive]
                else None
            ),
            "directive": directive,
            "operation": "id-part-count",
            "parts": parts,
            "valid_sample": good,
            "extra_part_sample": too_many,
            "extra_part_matches_id_pattern": bool(re.match(pattern, too_many)),
        }


class NeedView:
    """Supply the small NeedsView interface used by the graph evaluator."""

    def __init__(self, needs):
        self.needs = needs

    def values(self):
        return self.needs

    def filter_is_external(self, is_external):
        return NeedView(
            [n for n in self.needs if n.get("is_external", False) == is_external]
        )


def probe_graph(model, check_metamodel_graph):
    if set(model.needs_graph_check) != set(GRAPH_CASES):
        raise ValueError("the graph fixtures do not cover every configured graph check")
    for name, rule in model.needs_graph_check.items():
        source, allowed, disallowed = GRAPH_CASES[name]
        (relation,) = rule["check"]
        # External targets are also in the lookup view but are not rule subjects.
        attributes = {"type": "stkh_req", "is_external": True}
        allowed = [
            {"id": f"allowed_{index}", **attributes, **value}
            for index, value in enumerate(allowed)
        ]
        disallowed = {"id": "disallowed", **attributes, **disallowed}
        app = SimpleNamespace(
            config=SimpleNamespace(
                needs_types=model.needs_types,
                graph_checks={name: rule},
            )
        )
        base_subject = {"id": "subject", **source}
        for targets, warnings in (([], 0), (allowed, 0), ([*allowed, disallowed], 1)):
            subject = {
                **base_subject,
                relation: [target["id"] for target in targets],
            }
            with expect_warnings(warnings, name) as log:
                check_metamodel_graph(app, NeedView([subject, *targets]), log)
        message = log.warning_for_need.call_args.args[1]
        if disallowed["id"] not in message:
            raise AssertionError(f"{name}: wrong rejected target: {message!r}")

        with expect_warnings(1, f"{name} missing relation") as log:
            check_metamodel_graph(app, NeedView([base_subject]), log)
        missing_relation = log.warning_for_need.call_args.args[1]
        if relation not in missing_relation:
            raise AssertionError(f"{name}: missing relation not identified")

        unresolved = {**base_subject, relation: ["unresolved"]}
        with expect_warnings(1, f"{name} unresolved target") as log:
            check_metamodel_graph(app, NeedView([unresolved]), log)
        unresolved_warning = log.warning_for_need.call_args.args[1]
        if "unresolved" not in unresolved_warning:
            raise AssertionError(f"{name}: unresolved target not identified")

        result = {
            "source": ("graph_checks", name),
            "operation": "for-each-endpoint",
            "empty_warns": False,
            "mixed_warning": message,
            "missing_relation_warning": missing_relation,
            "unresolved_target_warning": unresolved_warning,
        }
        if relation == "derived_from":
            target = {"id": "missing_safety", **attributes}
            subject = {**base_subject, relation: [target["id"]]}
            with expect_warnings(2, f"{name} missing endpoint attribute") as log:
                check_metamodel_graph(app, NeedView([subject, target]), log)
            affected = [
                call.args[0]["id"] for call in log.warning_for_need.call_args_list
            ]
            if affected != [target["id"], subject["id"]]:
                raise AssertionError(
                    f"{name}: wrong subjects for missing safety: {affected}"
                )
            result["missing_endpoint_value_subjects"] = affected
        yield result


def probe_wording(model, check_for_prohibited_words):
    for rule in model.prohibited_words_checks:
        eligible = [
            entry["directive"]
            for entry in model.needs_types
            if not rule.types or set(rule.types).intersection(entry["tags"])
        ]
        app = SimpleNamespace(
            config=SimpleNamespace(
                needs_types=model.needs_types,
                prohibited_words_checks=[rule],
            )
        )
        checked = 0
        for field, words in rule.option_check.items():
            need = {"type": eligible[0], field: "Clear wording"}

            with expect_warnings(0, rule.name) as log:
                check_for_prohibited_words(app, need, log)
            for word in words:
                need[field] = f"({word.upper()})."
                with expect_warnings(1, rule.name) as log:
                    check_for_prohibited_words(app, need, log)
                checked += 1
            if rule.types:
                need["type"] = next(
                    entry["directive"]
                    for entry in model.needs_types
                    if entry["directive"] not in eligible
                )
                with expect_warnings(0, f"{rule.name} out of scope") as log:
                    check_for_prohibited_words(app, need, log)
        yield {
            "source": ("prohibited_words_checks", rule.name),
            "operation": "wording",
            "forbidden_words_tested": checked,
        }


def parity_needs(model, cases):
    """Build paired fixtures, including endpoints with mixed policy outcomes."""
    types = {entry["directive"]: entry for entry in model.needs_types}
    links = set(model.needs_links) | {"links", "parent_needs"}
    needs = []

    def need(directive, suffix, /, **overrides):
        kind = types[directive]
        fields = {
            field: next(value for value in SAMPLES if re.match(pattern, value))
            for field, pattern in kind["mandatory_options"].items()
            if field not in {"id", "version"}
        }
        parts = id_sample(kind).split("__")
        # Preserve qualified ID prefixes (e.g. std_req__iso26262__).
        parts[-1:] = ["fixture"] * (kind["parts"] - len(parts)) + [suffix]
        item = {
            **dict.fromkeys(links, ()),
            **fields,
            "id": "__".join(parts),
            "type": directive,
            "version": 1,
            **overrides,
        }
        for link in links:
            item[link] = list(item[link])
        needs.append(item)
        return item

    need("tool_req", "valid", safety="QM\n", title="Must-have")
    need(
        "tool_req",
        "invalid__extra",
        safety="UNRECOGNIZED",
        version=0,
        title="Clear\u00a0(MUST).",
        content="The resource really works.",
    )
    feature = need("feat", "allowed")
    disguised = need("stkh_req", "disguised", id="feat__disguised")
    need("feat_req", "empty")
    need(
        "feat_req",
        "valid",
        satisfied_by=[feature["id"], disguised["id"]],
        valid_from="v1.2٢",
    )
    need(
        "feat_req",
        "invalid",
        satisfied_by=[feature["id"], "testcase__fixture__invalid"],
    )
    need("testcase", "invalid", content="Just fixture notes")

    for index, (name, rule) in enumerate(model.needs_graph_check.items()):
        (relation,) = rule["check"]
        source, allowed, disallowed = GRAPH_CASES[name]
        source_type = source["type"]
        fields = {key: value for key, value in source.items() if key != "type"}
        good = [
            need("stkh_req", f"good_{index}_{i}", **attrs)["id"]
            for i, attrs in enumerate(allowed)
        ]
        bad = need("stkh_req", f"bad_{index}", **disallowed)["id"]
        if relation == "derived_from":
            need(
                source_type, f"mismatch_{index}", **fields, **{relation: [good[0], bad]}
            )
            bad = need("testcase", "missing_safety")["id"]
        need(source_type, f"empty_{index}", **fields)
        need(source_type, f"passing_{index}", **fields, **{relation: good})
        need(source_type, f"failing_{index}", **fields, **{relation: [*good, bad]})

    # Carry the effective inventory through the CLI as well as the upstream
    # unit probes. Version is an integer in the generated ReqIF profile.
    endpoints = {id_sample(kind): kind["directive"] for kind in types.values()}
    endpoints["not_a_need_id"] = "feat"
    used_endpoints = set()
    for index, case in enumerate(cases):
        operation = case["operation"]
        if operation not in {"pattern", "id-part-count", "linked-id-pattern"}:
            continue
        directive = case["directive"]
        name = f"parity_{index}"
        if operation == "id-part-count":
            item = need(directive, name)
            item["id"] += "__extra"
        elif operation == "linked-id-pattern":
            field = case["field"]
            good = case["valid_sample"]
            # The upstream sentinel starts with punctuation; use the same
            # nonmatching text without it to satisfy ReqIF's NCName syntax.
            bad = case["invalid_sample"].removeprefix("!")
            used_endpoints.update((good, bad))
            need(directive, name, **{field: [good]})
            need(directive, name + "_mixed", **{field: [good, bad]})
            need(directive, name + "_empty")
        else:
            field = case["field"]
            if field == "id":
                need(directive, name)
                item = need(directive, name + "_bad")
                item["id"] = "invalid_" + item["id"]
                continue
            good, bad, empty = case["valid_sample"], case["invalid_sample"], ""
            if field == "version":
                # The profile admits only nonnegative integers; none of those
                # fail the digit pattern, but zero tests S-Core's missing mode.
                good, bad, empty = 1, None, 0
            need(directive, name, **{field: good})
            need(directive, name + "_absent").pop(field, None)
            need(directive, name + "_empty", **{field: empty})
            if bad is not None:
                need(directive, name + "_bad", **{field: bad})
    for identifier in sorted(used_endpoints):
        need(endpoints[identifier], "link_target", id=identifier)
    return needs, links


def upstream_violations(model, needs):
    """Run only the pinned policy-file callbacks on an already assembled view."""
    from score_metamodel.checks.attributes_format import (
        check_for_prohibited_words,
        check_id_format,
    )
    from score_metamodel.checks.check_options import validate_links, validate_options
    from score_metamodel.checks.graph_checks import check_metamodel_graph

    config = SimpleNamespace(needs_types=model.needs_types)
    app = SimpleNamespace(config=config)
    types = {entry["directive"]: entry for entry in model.needs_types}
    diagnostics = []

    def record(name, log):
        for call in log.mock_calls:
            rule = name
            message = call.args[1] if call[0] == "warning_for_need" else call.args[2]
            if name in {"option", "link"}:
                field = call.args[1]
                if call[0] == "warning_for_need":
                    field = field.split("`")[1]
                rule = f"{name}.{field}"
                if call[0] == "warning_for_link":
                    message = f"linked identifier {message!r} does not meet {field!r}"
            diagnostics.append(
                {"rule": rule, "subject": call.args[0]["id"], "message": message}
            )
        log.reset_mock()

    log = Mock()
    for need in needs:
        kind = types.get(need["type"])
        if kind is None:
            continue
        validate_options(log, kind, need)
        record("option", log)
        validate_links(log, kind, need)
        record("link", log)
        check_id_format(app, need, log)
        record("id-parts", log)
    for check in model.prohibited_words_checks:
        config.prohibited_words_checks = [check]
        for need in needs:
            if need["type"] in types:
                check_for_prohibited_words(app, need, log)
        record(f"wording.{check.name}", log)
    for name, check in model.needs_graph_check.items():
        config.graph_checks = {name: check}
        check_metamodel_graph(app, NeedView(needs), log)
        record(f"graph.{name}", log)
    return diagnostics


def project_parity(cargo_req, model, cases):
    """Compare TOML and Lua reports with pinned Python on the same fixtures."""
    needs, links = parity_needs(model, cases)
    expected = Counter(
        (item["rule"], item["subject"]) for item in upstream_violations(model, needs)
    )

    objects, relations = [], []
    for need in needs:
        objects.append(
            {
                "id": need["id"],
                "type": "SOT-SCORE-" + need["type"].replace("_", "-").upper(),
                "values": {
                    key: value
                    for key, value in need.items()
                    if key not in links | {"id", "type"}
                },
            }
        )
        for link in sorted(links):
            for target in need[link]:
                relations.append(
                    {
                        "id": f"REL-{len(relations)}",
                        "type": "SRT-SCORE-" + link.replace("_", "-").upper(),
                        "source": need["id"],
                        "target": target,
                    }
                )

    with TemporaryDirectory(prefix="reqif-score-parity-") as directory:
        root = Path(directory)
        (root / "Cargo.toml").write_text(
            "[workspace]\nmembers = []\n[workspace.metadata.req]\n"
            'files = ["profile.toml", "fixture.yaml"]\n'
            'policies = [{rules = "rules.toml"}]\n',
            encoding="utf-8",
        )
        for path in [
            "generated/profile.toml",
            "generated/policy.json",
            "generated/rules.toml",
            "policy.lua",
        ]:
            shutil.copyfile(DEMO / path, root / Path(path).name)
        # One inline mapping per object with a known UTF-8 byte range.
        fixture = bytearray(b"reqif:\n  spec-object:\n")
        spans = {}
        for obj in objects:
            fixture.extend(b"    - ")
            start = len(fixture)
            fixture.extend(json.dumps(obj, ensure_ascii=False).encode())
            spans[obj["id"]] = (start, len(fixture))
            fixture.extend(b"\n")
        fixture.extend(b"  spec-relation:\n")
        for relation in relations:
            fixture.extend(b"    - " + json.dumps(relation).encode() + b"\n")
        (root / "fixture.yaml").write_bytes(fixture)
        for backend, command in (
            ("TOML", ["check"]),
            ("Lua", ["lua", "policy.lua", "--data", "policy.json"]),
        ):
            result = subprocess.run(
                [str(cargo_req), *command],
                cwd=root,
                capture_output=True,
                text=True,
                check=False,
            )
            actual = Counter()
            for line in result.stderr.splitlines():
                if "error[s-core." not in line:
                    continue
                diagnostic = re.search(
                    r"fixture\.yaml:(\d+)\.\.(\d+): error\[s-core\.([^]]+)] ([^:]+):",
                    line,
                )
                if not diagnostic:
                    raise AssertionError(f"{backend}: missing source span: {line}")
                start, end, rule, subject = diagnostic.groups()
                if (int(start), int(end)) != spans[subject]:
                    raise AssertionError(
                        f"{backend}: source span {start}..{end} for {subject!r} "
                        f"does not match {spans[subject]}"
                    )
                if backend == "TOML":
                    if rule.startswith(("option.", "link.")):
                        rule = ".".join(rule.split(".")[:2])
                    elif rule.startswith("id-parts."):
                        rule = "id-parts"
                actual[rule, subject] += 1
            if result.returncode != 1 or expected != actual:
                raise AssertionError(
                    f"{backend} project parity (exit {result.returncode}): missing {expected - actual}; "
                    f"extra {actual - expected}\n{result.stdout}{result.stderr}"
                )
    return {
        "objects": len(objects),
        "relations": len(relations),
        "matched_violations_per_backend": sum(expected.values()),
        "backends": ["TOML", "Lua", "Python"],
    }


def reqif_needs(file, model):
    """Project a ReqIF exchange document exported from the S-Core profile."""
    profile = tomllib.loads(
        (DEMO / "generated/profile.toml").read_text(encoding="utf-8")
    )["reqif"]
    fields = {item["id"]: item["key"] for item in profile["attribute-definition"]}
    directives = {
        binding["type"]: name for name, binding in profile["declarations"].items()
    }
    relation_types = {
        item["id"]: item["long_name"] for item in profile["spec-relation-type"]
    }
    links = set(model.needs_links) | set(relation_types.values())
    document = ElementTree.parse(file)
    needs = {}

    def reference(node, role):
        return node.find(f"{{*}}{role}")[0].text

    for node in document.findall(".//{*}SPEC-OBJECT"):
        identifier = node.attrib["IDENTIFIER"]
        directive = directives.get(reference(node, "TYPE"))
        need = {link: [] for link in links}
        need.update(id=identifier, type=directive)
        if directive is not None:
            for value in node.findall("{*}VALUES/*"):
                definition = reference(value, "DEFINITION")
                text = value.attrib["THE-VALUE"]
                if value.tag.endswith("}ATTRIBUTE-VALUE-INTEGER"):
                    text = int(text)
                need[fields[definition]] = text
        needs[identifier] = need
    for relation in document.findall(".//{*}SPEC-RELATION"):
        link = relation_types.get(reference(relation, "TYPE"))
        if link is not None:
            needs[reference(relation, "SOURCE")][link].append(
                reference(relation, "TARGET")
            )
    return list(needs.values())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "upstream", type=Path, help="checkout of the pinned docs-as-code revision"
    )
    parser.add_argument(
        "--cargo-req",
        type=Path,
        help="also compare real CLI results with the callbacks",
    )
    parser.add_argument(
        "--reqif",
        type=Path,
        help="also validate an exported S-Core ReqIF document using Python",
    )
    args = parser.parse_args()
    upstream = args.upstream.resolve()
    sys.path[:0] = [str(upstream), str(upstream / "src/extensions")]

    from score_metamodel import postprocess_need_links
    from score_metamodel.checks.attributes_format import (
        check_for_prohibited_words,
        check_id_format,
    )
    from score_metamodel.checks.check_options import validate_links, validate_options
    from score_metamodel.checks.graph_checks import check_metamodel_graph
    from score_metamodel.yaml_parser import load_metamodel_data

    metamodel = upstream / "src/extensions/score_metamodel/metamodel.yaml"
    if metamodel.read_bytes() != (DEMO / "upstream/metamodel.yaml").read_bytes():
        raise ValueError("the supplied S-Core metamodel differs from the pinned input")
    policy = json.loads((DEMO / "generated/policy.json").read_text(encoding="utf-8"))
    expected = set(declared_rules(policy))
    model = load_metamodel_data(metamodel)
    postprocess_need_links(model.needs_types)
    known_ids = [id_sample(need_type) for need_type in model.needs_types]
    results = []
    for need_type in model.needs_types:
        results.extend(probe_options(policy, need_type, validate_options))
        results.extend(probe_links(need_type, known_ids, validate_links))
    results.extend(probe_id_parts(policy, model, check_id_format))
    results.extend(probe_graph(model, check_metamodel_graph))
    results.extend(probe_wording(model, check_for_prohibited_words))
    covered = {result["source"] for result in results if result["source"] is not None}
    if expected != covered:
        raise ValueError(
            f"uncovered rules: {expected - covered}; unknown rules: {covered - expected}"
        )
    report = {
        "declared_rules": len(expected),
        "effective_rules": len(results),
        "need_types": len(model.needs_types),
        "link_definitions": len(model.needs_links),
        "results": results,
    }
    if args.cargo_req:
        report["project_parity"] = project_parity(
            args.cargo_req.resolve(), model, results
        )
    violations = []
    if args.reqif:
        violations = upstream_violations(model, reqif_needs(args.reqif, model))
        report["document_violations"] = violations
    print(json.dumps(report, indent=2))
    if violations:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
