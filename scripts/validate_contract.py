#!/usr/bin/env python3
"""Dependency-free structural checks; full OpenAPI spec validation is available via npx Redocly."""

import json, pathlib, re

root = pathlib.Path(__file__).resolve().parents[1]
doc = json.loads((root / "contracts/openapi.yaml").read_text())
ops = []


def visit(value):
    if isinstance(value, dict):
        if "$ref" in value:
            assert value["$ref"].startswith("#/"), "Only local refs allowed"
            target = doc
            for key in value["$ref"][2:].split("/"):
                target = target[key]
        for v in value.values():
            visit(v)
    elif isinstance(value, list):
        for v in value:
            visit(v)


visit(doc)
for path, item in doc["paths"].items():
    for method, op in item.items():
        assert method in {"get", "post", "put", "patch", "delete"}
        ops.append(op["operationId"])
        assert op.get("responses")
        params = {p["name"] for p in op.get("parameters", []) if p["in"] == "path"}
        assert params == set(re.findall(r"{([^}]+)}", path)), path
assert len(ops) == len(set(ops))
assert doc["servers"][0]["url"] == "/api/v1"
assert doc["components"]["securitySchemes"]["cookieAuth"]["name"] == "lingo_session"
print(
    f"PASS: {len(ops)} unique operations; local references and path parameters resolve"
)
