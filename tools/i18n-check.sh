#!/usr/bin/env bash
# Prüft, dass ui/locales/de.json und en.json dieselben Schlüssel und Platzhalter haben.
# Exit 1 bei Abweichungen.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
node - "$ROOT/ui/locales" <<'JS'
const fs = require("fs");
const dir = process.argv[2];
const load = (l) => JSON.parse(fs.readFileSync(`${dir}/${l}.json`, "utf8"));
const flat = (o, p = "") => Object.entries(o).flatMap(([k, v]) =>
  typeof v === "object" ? flat(v, `${p}${k}.`) : [[`${p}${k}`, String(v)]]);
const de = new Map(flat(load("de"))), en = new Map(flat(load("en")));
const vars = (s) => [...s.matchAll(/{{(\w+)}}/g)].map((m) => m[1]).sort().join(",");
const problems = [];
for (const k of de.keys()) if (!en.has(k)) problems.push(`nur in de.json: ${k}`);
for (const k of en.keys()) if (!de.has(k)) problems.push(`nur in en.json: ${k}`);
for (const [k, v] of de) if (en.has(k) && vars(v) !== vars(en.get(k))) problems.push(`Platzhalter verschieden: ${k}`);
for (const [k, v] of de) if (/(ae|oe|ue)/.test(v) && /\b\w*(Groesse|Aender|Moeglich|fuer|ueber)\w*/i.test(v)) problems.push(`umschriebener Umlaut? ${k}: ${v}`);
if (problems.length) { problems.forEach((p) => console.log(p)); process.exit(1); }
console.log(`${de.size} Schlüssel, de und en gleich`);
JS
