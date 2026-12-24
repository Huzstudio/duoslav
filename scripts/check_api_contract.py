#!/usr/bin/env python3
"""Validate public/local API response shapes. Run with: uv run --with jsonschema python scripts/check_api_contract.py"""

import argparse, json, pathlib, urllib.request, urllib.error, urllib.parse
from jsonschema import Draft202012Validator

root = pathlib.Path(__file__).resolve().parents[1]
doc = json.loads((root / "contracts/openapi.yaml").read_text())
ap = argparse.ArgumentParser()
ap.add_argument("--base-url", default="http://127.0.0.1:8080")
args = ap.parse_args()
assert urllib.parse.urlparse(args.base_url).hostname in {"127.0.0.1", "localhost"}
checks = [
    ("/curriculum", "Curriculum", 200),
    ("/curriculum?locale=ru", "Curriculum", 200),
    ("/lessons/83", "Lesson", 200),
    ("/lessons/94?locale=ru", "Lesson", 200),
    ("/progress", "Error", 401),
    ("/reviews", "Error", 401),
    ("/auth/me", "Error", 401),
]
for path, name, expected in checks:
    try:
        response = urllib.request.urlopen(args.base_url + "/api/v1" + path)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        assert response.status == expected, (path, response.status)
        payload = json.load(response)
        schema = {
            "$ref": "#/components/schemas/" + name,
            "components": doc["components"],
        }
        Draft202012Validator(schema).validate(payload)
print(f"PASS: {len(checks)} live response shapes match the contract")
