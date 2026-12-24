#!/usr/bin/env python3
"""Validate synthetic PostgreSQL test responses against the actual OpenAPI contract."""

import json
import pathlib
import re
import sys
from urllib.parse import urlsplit
from jsonschema import Draft202012Validator

root = pathlib.Path(__file__).resolve().parents[1]
contract = json.loads((root / "contracts/openapi.yaml").read_text())
trace = json.loads(pathlib.Path(sys.argv[1]).read_text())
checked = 0
for sample in trace:
    path = urlsplit(sample["path"]).path
    found = None
    for pattern, methods in contract["paths"].items():
        if (
            re.fullmatch(re.sub(r"\{[^}]+\}", r"[^/]+", pattern), path)
            and sample["method"].lower() in methods
        ):
            found = methods[sample["method"].lower()]
            break
    assert found is not None, sample["method"] + " " + path
    responses = found["responses"]
    response = responses.get(str(sample["status"]), responses.get("default"))
    assert response is not None, (path, sample["status"])
    if "$ref" in response:
        response = contract["components"]["responses"][response["$ref"].split("/")[-1]]
    schema = response["content"]["application/json"]["schema"]
    Draft202012Validator({**schema, "components": contract["components"]}).validate(
        sample["body"]
    )
    checked += 1
print(f"PASS: {checked} synthetic integration response bodies match OpenAPI schemas")
