"""Inventory policy.json and exercise the pinned S-Core validator callbacks."""

import argparse
import json
import re
import shutil
import subprocess
import sys
from collections import Counter
from contextlib import contextmanager
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import Mock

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


def parity_needs(model):
    """Build paired fixtures, including endpoints with mixed policy outcomes."""
    types = {entry["directive"]: entry for entry in model.needs_types}
    links = set(model.needs_links) | {"links", "parent_needs"}
    needs = []

    def need(directive, name, **overrides):
        kind = types[directive]
        fields = {
            field: next(value for value in SAMPLES if re.match(pattern, value))
            for field, pattern in kind["mandatory_options"].items()
            if field not in {"id", "version"}
        }
        parts = id_sample(kind).split("__")
        # Preserve qualified ID prefixes (e.g. std_req__iso26262__).
        parts[-1:] = ["fixture"] * (kind["parts"] - len(parts)) + [name]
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
    return needs, links


def project_parity(cargo_req, model):
    """Compare project diagnostics with pinned callbacks on the same fixtures."""
    from score_metamodel.checks.attributes_format import (
        check_for_prohibited_words,
        check_id_format,
    )
    from score_metamodel.checks.check_options import validate_links, validate_options
    from score_metamodel.checks.graph_checks import check_metamodel_graph

    needs, links = parity_needs(model)
    config = SimpleNamespace(needs_types=model.needs_types)
    app = SimpleNamespace(config=config)
    types = {entry["directive"]: entry for entry in model.needs_types}
    expected = Counter()

    def record(name, log):
        for call in log.mock_calls:
            rule = name
            if name in {"option", "link"}:
                field = call.args[1]
                if call[0] == "warning_for_need":
                    field = field.split("`")[1]
                rule = f"{name}.{field}"
            expected[rule, call.args[0]["id"]] += 1
        log.reset_mock()

    log = Mock()
    for need in needs:
        kind = types[need["type"]]
        validate_options(log, kind, need)
        record("option", log)
        validate_links(log, kind, need)
        record("link", log)
        check_id_format(app, need, log)
        record("id-parts", log)
    for check in model.prohibited_words_checks:
        config.prohibited_words_checks = [check]
        for need in needs:
            check_for_prohibited_words(app, need, log)
        record(f"wording.{check.name}", log)
    for name, check in model.needs_graph_check.items():
        config.graph_checks = {name: check}
        check_metamodel_graph(app, NeedView(needs), log)
        record(f"graph.{name}", log)

    def model_id(prefix, name):
        return prefix + name.replace("_", "-").upper()

    objects, relations = [], []
    for need in needs:
        objects.append(
            {
                "id": need["id"],
                "type": model_id("SOT-SCORE-", need["type"]),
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
                        "type": model_id("SRT-SCORE-", link),
                        "source": need["id"],
                        "target": target,
                    }
                )

    with TemporaryDirectory(prefix="reqif-score-parity-") as directory:
        root = Path(directory)
        (root / "Cargo.toml").write_text(
            "[workspace]\nmembers = []\n[workspace.metadata.req]\n"
            'files = ["profile.toml", "fixture.yaml"]\n'
            'policies = [{script = "policy.lua", data = "policy.json"}]\n',
            encoding="utf-8",
        )
        for path in ["generated/profile.toml", "generated/policy.json", "policy.lua"]:
            shutil.copyfile(DEMO / path, root / Path(path).name)
        fixture = {"reqif": {"spec-object": objects, "spec-relation": relations}}
        (root / "fixture.yaml").write_text(
            json.dumps(fixture, ensure_ascii=False), encoding="utf-8"
        )
        result = subprocess.run(
            [str(cargo_req), "check"],
            cwd=root,
            capture_output=True,
            text=True,
            check=False,
        )

    actual = Counter()
    for rule, subject in re.findall(
        r"error\[s-core\.([^]]+)] ([^:\n]+):", result.stderr
    ):
        actual[rule, subject] += 1
    if result.returncode != 1 or expected != actual:
        raise AssertionError(
            f"project parity (exit {result.returncode}): missing {expected - actual}; "
            f"extra {actual - expected}\n{result.stdout}{result.stderr}"
        )
    return {
        "objects": len(objects),
        "relations": len(relations),
        "matched_violations": sum(actual.values()),
    }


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
        report["project_parity"] = project_parity(args.cargo_req.resolve(), model)
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
