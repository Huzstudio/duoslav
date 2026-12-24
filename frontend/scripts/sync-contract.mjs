// The backend contract and frontend are versioned together in this repository.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const source = fileURLToPath(new URL("../../contracts/openapi.yaml", import.meta.url));
const output = fileURLToPath(new URL("../src/lib/api/schema.d.ts", import.meta.url));
const version = JSON.parse(readFileSync(source, "utf8")).info.version;

execFileSync("openapi-typescript", [source, "-o", output], { stdio: "inherit" });
const generated = readFileSync(output, "utf8");
writeFileSync(output, `// GENERATED from contracts/openapi.yaml (contract ${version}) by scripts/sync-contract.mjs. Do not edit.\n${generated}`);
