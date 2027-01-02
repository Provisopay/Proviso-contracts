#!/usr/bin/env bash
# Dependency and license review for the four Proviso repos. Task: H-10.
#
# Usage:
#   scripts/dependency-review.sh <contracts> <sdk> <api> <web> [--out <file>] [--offline]
#
# Lists every direct and indirect dependency with its version and license,
# runs the audit services (pnpm audit, cargo audit), flags missing, unknown,
# custom and copyleft licenses, duplicate versions, Git sources and the
# packages banned in docs/Constraints.md section 2, and writes one Markdown
# report (default: dependency-review.md in the current directory).
#
# Exit codes:
#   0  no serious finding
#   1  at least one serious finding (see the report)
#   2  usage error, or a required tool is missing
#
# Serious: banned package at any depth, copyleft or unknown license in a
# shipped dependency, high or critical advisory, an audit service that could
# not be reached (unless --offline), a repo that is not installed, or a
# missing tool. Everything else is a warning. Nothing is skipped silently.
#
# Needs: bash, pnpm 10 (for `pnpm licenses`), cargo, cargo-audit, and node or
# python3 to read JSON. Network access unless --offline is given.
set -euo pipefail

PROJECT_LICENSE="Apache-2.0"   # docs/Decision.md D-025
TIMEOUT_SECS="${DEPENDENCY_REVIEW_TIMEOUT:-900}"

usage() {
  cat <<EOF
Usage: $0 <contracts> <sdk> <api> <web> [--out <file>] [--offline]

  <contracts>  path to proviso-contracts (Cargo workspace)
  <sdk> <api> <web>
               paths to the three pnpm repos
  --out FILE   where to write the Markdown report (default: dependency-review.md)
  --offline    skip the audit services; reported as a WARNING, never a pass

Environment:
  DEPENDENCY_REVIEW_TIMEOUT  seconds allowed per external command (default 900)
EOF
}

die() {
  echo "dependency-review: $*" >&2
  exit 2
}

# ---------------------------------------------------------------------------
# Arguments
# ---------------------------------------------------------------------------
OUT="dependency-review.md"
OFFLINE=0
REPOS=()
while [ $# -gt 0 ]; do
  case "$1" in
    --out)
      [ $# -ge 2 ] || die "--out needs a file name"
      OUT="$2"; shift 2 ;;
    --out=*) OUT="${1#--out=}"; shift ;;
    --offline) OFFLINE=1; shift ;;
    -h|--help) usage; exit 0 ;;
    --*) usage >&2; die "unknown option: $1" ;;
    *) REPOS+=("$1"); shift ;;
  esac
done
if [ "${#REPOS[@]}" -ne 4 ]; then
  usage >&2
  die "expected four repo paths, got ${#REPOS[@]}"
fi
for p in "${REPOS[@]}"; do
  [ -d "$p" ] || die "not a directory: $p"
done
CONTRACTS_DIR="${REPOS[0]}"
SDK_DIR="${REPOS[1]}"
API_DIR="${REPOS[2]}"
WEB_DIR="${REPOS[3]}"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

SERIOUS_TOTAL=0
WARN_TOTAL=0
TOOL_LINES="$WORK/tools.md"
: > "$TOOL_LINES"

# ---------------------------------------------------------------------------
# Tools
# ---------------------------------------------------------------------------
have() { command -v "$1" >/dev/null 2>&1; }

tool_line() { printf '| %s | %s |\n' "$1" "$2" >> "$TOOL_LINES"; }

MISSING_REQUIRED=0
if have pnpm; then
  tool_line "pnpm" "$(pnpm --version 2>/dev/null | tr -d '\r' | head -n 1)"
else
  tool_line "pnpm" "MISSING"
  echo "dependency-review: pnpm is not installed; the three TypeScript repos cannot be reviewed" >&2
  MISSING_REQUIRED=1
fi
if have cargo; then
  tool_line "cargo" "$(cargo --version 2>/dev/null | tr -d '\r' | head -n 1)"
else
  tool_line "cargo" "MISSING"
  echo "dependency-review: cargo is not installed; the contracts repo cannot be reviewed" >&2
  MISSING_REQUIRED=1
fi

JSON_RUNNER=""
if have node; then
  JSON_RUNNER="node"
  tool_line "JSON reader" "node $(node --version 2>/dev/null | tr -d '\r')"
elif have python3 && python3 -c 'import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)' >/dev/null 2>&1; then
  JSON_RUNNER="python3"
  tool_line "JSON reader" "$(python3 --version 2>&1 | tr -d '\r')"
elif have python && python -c 'import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)' >/dev/null 2>&1; then
  JSON_RUNNER="python"
  tool_line "JSON reader" "$(python --version 2>&1 | tr -d '\r')"
else
  tool_line "JSON reader" "MISSING (need node or python3)"
  echo "dependency-review: neither node nor python3 is installed; cannot read JSON output" >&2
  MISSING_REQUIRED=1
fi
[ "$MISSING_REQUIRED" -eq 0 ] || die "a required tool is missing (see above). Nothing was reviewed."

HAVE_CARGO_AUDIT=0
if cargo audit --version >/dev/null 2>&1; then
  HAVE_CARGO_AUDIT=1
  tool_line "cargo-audit" "$(cargo audit --version 2>/dev/null | tr -d '\r' | head -n 1)"
else
  tool_line "cargo-audit" "MISSING (install with: cargo install cargo-audit --locked)"
fi
if [ "$OFFLINE" -eq 1 ]; then
  tool_line "mode" "OFFLINE: audit services skipped on request"
else
  tool_line "mode" "online"
fi

# Run a command with a time limit when `timeout` exists.
run_to() {
  if have timeout; then
    timeout "$TIMEOUT_SECS" "$@"
  else
    "$@"
  fi
}

# ---------------------------------------------------------------------------
# JSON to TSV converters. One script per language; the first argument names
# the kind of input, the second is the file to read.
# ---------------------------------------------------------------------------
NODE_SCRIPT=$(cat <<'EOF'
const fs = require("fs");
const kind = process.argv[1];
const file = process.argv[2];
let j;
try {
  j = JSON.parse(fs.readFileSync(file, "utf8"));
} catch (e) {
  console.error("invalid JSON in " + file + ": " + e.message);
  process.exit(3);
}
const out = [];
// Empty fields become "-" so tab-separated columns never collapse in bash.
const esc = (s) => (s === null || s === undefined || s === "" ? "-" : String(s).replace(/[\t\r\n]+/g, " "));
const row = (...c) => out.push(c.map(esc).join("\t"));
const fail = (m) => { console.error(m); process.exit(4); };
if (kind === "pnpm-licenses") {
  if (j && j.error) fail((j.error.code || "error") + ": " + (j.error.message || ""));
  for (const lic of Object.keys(j)) {
    for (const p of j[lic]) {
      for (const v of (p.versions || [])) row(p.name, v, p.license || lic);
    }
  }
} else if (kind === "pnpm-audit") {
  if (j && j.error) fail((j.error.code || "error") + ": " + (j.error.message || ""));
  if (!j || !j.advisories || !j.metadata) fail("unexpected pnpm audit output");
  const dev = {};
  for (const a of (j.actions || [])) {
    for (const r of (a.resolves || [])) {
      if (!(r.id in dev)) dev[r.id] = true;
      if (!r.dev) dev[r.id] = false;
    }
  }
  const m = (j.metadata.vulnerabilities || {});
  row("#meta", m.info || 0, m.low || 0, m.moderate || 0, m.high || 0, m.critical || 0);
  for (const id of Object.keys(j.advisories)) {
    const a = j.advisories[id];
    const versions = (a.findings || []).map((f) => f.version).join(" ");
    row(a.severity || "unknown", a.module_name, a.github_advisory_id || a.id, a.title,
        a.vulnerable_versions, a.patched_versions, a.url, dev[a.id] === false ? "shipped" : "dev only", versions);
  }
} else if (kind === "package-json") {
  const kinds = { dependencies: "prod", devDependencies: "dev", optionalDependencies: "optional" };
  for (const k of Object.keys(kinds)) {
    for (const name of Object.keys(j[k] || {})) row(name, kinds[k], j[k][name]);
  }
} else if (kind === "cargo-metadata") {
  if (!j || !j.packages || !j.resolve) fail("unexpected cargo metadata output");
  const ws = new Set(j.workspace_members || []);
  const nodes = new Map((j.resolve.nodes || []).map((n) => [n.id, n]));
  const pk = new Map(j.packages.map((p) => [p.id, p]));
  // Shipped: reachable from a workspace member through normal dependencies
  // only. Dev and build dependencies do not end up in the contract.
  const shipped = new Set();
  const stack = [...ws];
  while (stack.length) {
    const id = stack.pop();
    if (shipped.has(id)) continue;
    shipped.add(id);
    const n = nodes.get(id);
    if (!n) continue;
    for (const d of (n.deps || [])) {
      if ((d.dep_kinds || []).some((k) => k.kind === null || k.kind === undefined || k.kind === "normal")) stack.push(d.pkg);
    }
  }
  const direct = new Set();
  for (const id of ws) {
    const n = nodes.get(id);
    for (const d of ((n && n.deps) || [])) direct.add(d.pkg);
  }
  for (const p of j.packages) {
    let src = "path";
    if (ws.has(p.id)) src = "workspace";
    else if (p.source && p.source.startsWith("registry+")) src = "registry";
    else if (p.source && p.source.startsWith("git+")) src = "git";
    else if (p.source) src = "other";
    row(p.name, p.version, p.license || "", direct.has(p.id) ? "direct" : "indirect", shipped.has(p.id) ? "yes" : "no", src);
  }
  for (const id of ws) {
    const p = pk.get(id);
    for (const d of ((p && p.dependencies) || [])) row("#dep", d.name, d.req, d.kind || "normal", d.source || "");
  }
} else if (kind === "cargo-audit") {
  if (!j || !j.vulnerabilities) fail("unexpected cargo audit output");
  const v = j.vulnerabilities;
  row("#meta", v.count || 0);
  for (const e of (v.list || [])) {
    const a = e.advisory || {};
    const p = e.package || {};
    const patched = ((e.versions && e.versions.patched) || []).join(" ");
    row("vulnerability", p.name, p.version, a.id, a.title, a.url || "", a.cvss || "", patched);
  }
  const w = j.warnings || {};
  const lists = Array.isArray(w) ? { warning: w } : w;
  for (const k of Object.keys(lists)) {
    for (const e of (lists[k] || [])) {
      const a = e.advisory || {};
      const p = e.package || {};
      row("warning:" + (e.kind || k), p.name, p.version, a.id || "", a.title || "", a.url || "", "", "");
    }
  }
} else {
  console.error("unknown kind: " + kind);
  process.exit(3);
}
process.stdout.write(out.join("\n") + (out.length ? "\n" : ""));
EOF
)

PY_SCRIPT=$(cat <<'EOF'
import json, sys
kind, path = sys.argv[1], sys.argv[2]
try:
    with open(path, encoding="utf-8") as f:
        j = json.load(f)
except Exception as e:
    sys.stderr.write("invalid JSON in %s: %s\n" % (path, e))
    sys.exit(3)
out = []
def esc(s):
    # Empty fields become "-" so tab-separated columns never collapse in bash.
    if s is None or s == "":
        return "-"
    return str(s).replace("\t", " ").replace("\r", " ").replace("\n", " ")
def row(*c):
    out.append("\t".join(esc(x) for x in c))
def fail(m):
    sys.stderr.write(m + "\n")
    sys.exit(4)
if kind == "pnpm-licenses":
    if isinstance(j, dict) and "error" in j:
        fail("%s: %s" % (j["error"].get("code", "error"), j["error"].get("message", "")))
    for lic, pkgs in j.items():
        for p in pkgs:
            for v in p.get("versions", []):
                row(p.get("name"), v, p.get("license") or lic)
elif kind == "pnpm-audit":
    if isinstance(j, dict) and "error" in j:
        fail("%s: %s" % (j["error"].get("code", "error"), j["error"].get("message", "")))
    if not isinstance(j, dict) or "advisories" not in j or "metadata" not in j:
        fail("unexpected pnpm audit output")
    dev = {}
    for a in j.get("actions", []):
        for r in a.get("resolves", []):
            if r.get("id") not in dev:
                dev[r.get("id")] = True
            if not r.get("dev"):
                dev[r.get("id")] = False
    m = j["metadata"].get("vulnerabilities", {})
    row("#meta", m.get("info", 0), m.get("low", 0), m.get("moderate", 0), m.get("high", 0), m.get("critical", 0))
    for aid, a in j["advisories"].items():
        versions = " ".join(str(f.get("version")) for f in a.get("findings", []))
        row(a.get("severity", "unknown"), a.get("module_name"), a.get("github_advisory_id") or a.get("id"), a.get("title"),
            a.get("vulnerable_versions"), a.get("patched_versions"), a.get("url"),
            "shipped" if dev.get(a.get("id")) is False else "dev only", versions)
elif kind == "package-json":
    for k, label in (("dependencies", "prod"), ("devDependencies", "dev"), ("optionalDependencies", "optional")):
        for name, spec in (j.get(k) or {}).items():
            row(name, label, spec)
elif kind == "cargo-metadata":
    if not isinstance(j, dict) or "packages" not in j or not j.get("resolve"):
        fail("unexpected cargo metadata output")
    ws = set(j.get("workspace_members", []))
    nodes = {n["id"]: n for n in j["resolve"].get("nodes", [])}
    pk = {p["id"]: p for p in j["packages"]}
    shipped = set()
    stack = list(ws)
    while stack:
        i = stack.pop()
        if i in shipped:
            continue
        shipped.add(i)
        n = nodes.get(i)
        if not n:
            continue
        for d in n.get("deps", []):
            if any(k.get("kind") in (None, "normal") for k in d.get("dep_kinds", [])):
                stack.append(d["pkg"])
    direct = set()
    for i in ws:
        for d in (nodes.get(i) or {}).get("deps", []):
            direct.add(d["pkg"])
    for p in j["packages"]:
        s = p.get("source")
        if p["id"] in ws:
            src = "workspace"
        elif s and s.startswith("registry+"):
            src = "registry"
        elif s and s.startswith("git+"):
            src = "git"
        elif s:
            src = "other"
        else:
            src = "path"
        row(p["name"], p["version"], p.get("license") or "", "direct" if p["id"] in direct else "indirect",
            "yes" if p["id"] in shipped else "no", src)
    for i in ws:
        for d in (pk.get(i) or {}).get("dependencies", []):
            row("#dep", d.get("name"), d.get("req"), d.get("kind") or "normal", d.get("source") or "")
elif kind == "cargo-audit":
    if not isinstance(j, dict) or "vulnerabilities" not in j:
        fail("unexpected cargo audit output")
    v = j["vulnerabilities"]
    row("#meta", v.get("count", 0))
    for e in v.get("list", []):
        a = e.get("advisory") or {}
        p = e.get("package") or {}
        patched = " ".join((e.get("versions") or {}).get("patched", []))
        row("vulnerability", p.get("name"), p.get("version"), a.get("id"), a.get("title"), a.get("url") or "", a.get("cvss") or "", patched)
    w = j.get("warnings") or {}
    lists = {"warning": w} if isinstance(w, list) else w
    for k, entries in lists.items():
        for e in entries or []:
            a = e.get("advisory") or {}
            p = e.get("package") or {}
            row("warning:" + (e.get("kind") or k), p.get("name"), p.get("version"), a.get("id") or "", a.get("title") or "", a.get("url") or "", "", "")
else:
    sys.stderr.write("unknown kind: %s\n" % kind)
    sys.exit(3)
sys.stdout.buffer.write(("\n".join(out) + ("\n" if out else "")).encode("utf-8"))
EOF
)

# json_to_tsv <kind> <file>  -> TSV on stdout. Exit 4 = the tool reported an
# error inside its JSON; exit 3 = unreadable output.
json_to_tsv() {
  case "$JSON_RUNNER" in
    node) node -e "$NODE_SCRIPT" "$1" "$2" ;;
    python3) python3 -I -c "$PY_SCRIPT" "$1" "$2" ;;
    python) python -I -c "$PY_SCRIPT" "$1" "$2" ;;
  esac
}

# ---------------------------------------------------------------------------
# Policy
# ---------------------------------------------------------------------------

# Banned packages: docs/Constraints.md section 2. Prints the reason, or
# returns 1 when the package is allowed.
banned_reason() {
  case "$1" in
    stellar-sdk|soroban-client) echo "old Stellar package; use @stellar/stellar-sdk" ;;
    ethers|web3|viem|wagmi|@wagmi/*) echo "wrong chain" ;;
    redis|ioredis|@redis/client|kafkajs|node-rdkafka|amqplib|amqp-connection-manager|bull|bullmq) echo "extra service not needed; use PostgreSQL and pg-boss" ;;
    prisma|@prisma/client|typeorm|sequelize|knex) echo "one data layer: Drizzle" ;;
    express|@nestjs/core|@nestjs/common) echo "one server framework: Fastify" ;;
    graphql|@apollo/server|@apollo/client|@trpc/server|@trpc/client) echo "one API style: REST with Zod" ;;
    redux|@reduxjs/toolkit|react-redux|mobx|mobx-react|mobx-react-lite|zustand|jotai) echo "global copies of money data go stale" ;;
    axios|moment|lodash) echo "unneeded; use fetch, built-in dates, small helpers" ;;
    @mui/*|@chakra-ui/*|bootstrap|react-bootstrap|styled-components|@emotion/react|@emotion/styled|@emotion/css) echo "one styling system: Tailwind" ;;
    posthog-js|mixpanel-browser|@amplitude/analytics-browser|@segment/analytics-next|react-ga|react-ga4|@vercel/analytics|@hotjar/browser|logrocket|rrweb|@fullstory/browser) echo "analytics or session recording is not allowed in v1" ;;
    *) return 1 ;;
  esac
}

# Rank of one license id (lower-cased): 0 permissive, 1 weak copyleft,
# 2 copyleft, 3 unknown. A "WITH exception" is judged by its base license.
license_rank() {
  local id="$1"
  id="${id%% with *}"
  id="${id%+}"
  id="${id%-only}"
  id="${id%-or-later}"
  case "$id" in
    agpl*|gpl*|lgpl*|sspl*|eupl*|cc-by-sa*|cc-by-nc*|osl*|cpal*|rpl*|sleepycat|cecill*|qpl*|ms-rl) echo 2 ;;
    mpl*|epl*|cddl*|cpl*|artistic-1*) echo 1 ;;
    mit|mit-0|"mit*"|"mit license"|x11|apache-2.0|apache-2|"apache 2.0"|"apache*"|"apache license 2.0"|0bsd|bsd-0-clause|bsd-1-clause|bsd-2-clause*|bsd-3-clause*|bsd|"bsd*"|"new bsd"|isc|unlicense|cc0-1.0|zlib|bluoak-1.0.0|blueoak-1.0.0|python-2.0|psf-2.0|unicode-3.0|unicode-dfs-2016|bsl-1.0|wtfpl|cc-by-3.0|cc-by-4.0|artistic-2.0|postgresql|ncsa|openssl|ruby|ms-pl|"public domain"|afl-2.1|afl-3.0|ofl-1.1|upl-1.0) echo 0 ;;
    *) echo 3 ;;
  esac
}

trim() {
  local s="$1"
  s="${s#"${s%%[![:space:]]*}"}"
  s="${s%"${s##*[![:space:]]}"}"
  printf '%s' "$s"
}

# classify_license <expression> -> permissive | weak-copyleft | copyleft |
# unknown | custom | missing. For "A OR B" the best option counts; for
# "A AND B" the worst. "A/B" is read as OR (old Cargo style). Parentheses are
# dropped, so AND is judged after OR, which matches "(MIT OR X) AND Y".
classify_license() {
  local expr lower worst=0 best r and_part or_part
  expr="$(trim "${1//[()]/}")"
  lower="${expr,,}"
  case "$lower" in
    ""|-|null|undefined|unknown|none) echo "missing"; return ;;
    *"see license in"*|*custom*|unlicensed|*proprietary*) echo "custom"; return ;;
  esac
  lower="${lower// and /|}"
  lower="${lower// or /;}"
  lower="${lower//\//;}"
  local old_ifs="$IFS"
  IFS='|'
  for and_part in $lower; do
    best=3
    IFS=';'
    for or_part in $and_part; do
      r="$(license_rank "$(trim "$or_part")")"
      [ "$r" -lt "$best" ] && best="$r"
    done
    IFS='|'
    [ "$best" -gt "$worst" ] && worst="$best"
  done
  IFS="$old_ifs"
  case "$worst" in
    0) echo "permissive" ;;
    1) echo "weak-copyleft" ;;
    2) echo "copyleft" ;;
    *) echo "unknown" ;;
  esac
}

# ---------------------------------------------------------------------------
# Findings and report pieces
# ---------------------------------------------------------------------------
md() { printf '%s' "${1//|/\\|}"; }

# finding <repo-key> <serious|warning> <markdown text>
finding() {
  local key="$1" level="$2" text="$3"
  case "$level" in
    serious)
      printf -- '- %s\n' "$text" >> "$WORK/$key.serious"
      SERIOUS_TOTAL=$((SERIOUS_TOTAL + 1)) ;;
    warning)
      printf -- '- %s\n' "$text" >> "$WORK/$key.warn"
      WARN_TOTAL=$((WARN_TOTAL + 1)) ;;
  esac
}

# meta <repo-key> <name> <value>
meta() { printf '%s=%s\n' "$2" "$3" >> "$WORK/$1.meta"; }
get_meta() { grep "^$2=" "$WORK/$1.meta" 2>/dev/null | tail -n 1 | cut -d= -f2- || true; }

init_repo() {
  local key="$1"
  : > "$WORK/$key.serious"
  : > "$WORK/$key.warn"
  : > "$WORK/$key.meta"
  : > "$WORK/$key.pkgs"
  : > "$WORK/$key.table"
  : > "$WORK/$key.audit"
  meta "$key" audit "not run"
}

# analyze_packages <repo-key> <ecosystem>
# Reads $key.pkgs: name<TAB>version<TAB>license<TAB>direct|indirect<TAB>shipped yes|no<TAB>source
# Writes $key.table rows and findings.
analyze_packages() {
  local key="$1" eco="$2"
  local name version license direct shipped source cls reason scope
  local n_total=0 n_direct=0 n_shipped=0 n_perm=0 n_weak=0 n_copy=0 n_unknown=0 n_missing=0 n_custom=0
  while IFS=$'\t' read -r name version license direct shipped source; do
    [ -n "$name" ] || continue
    [ "$license" = "-" ] && license=""
    if [ "$source" = "workspace" ]; then
      printf '| `%s` | %s | %s | workspace | - | - |\n' "$(md "$name")" "$(md "$version")" "$(md "$PROJECT_LICENSE (this repo)")" >> "$WORK/$key.table"
      continue
    fi
    n_total=$((n_total + 1))
    [ "$direct" = "direct" ] && n_direct=$((n_direct + 1))
    [ "$shipped" = "yes" ] && n_shipped=$((n_shipped + 1))
    cls="$(classify_license "$license")"
    case "$cls" in
      permissive) n_perm=$((n_perm + 1)) ;;
      weak-copyleft) n_weak=$((n_weak + 1)) ;;
      copyleft) n_copy=$((n_copy + 1)) ;;
      unknown) n_unknown=$((n_unknown + 1)) ;;
      missing) n_missing=$((n_missing + 1)) ;;
      custom) n_custom=$((n_custom + 1)) ;;
    esac
    if [ "$shipped" = "yes" ]; then scope="shipped"; else scope="dev only"; fi
    printf '| `%s` | %s | %s | %s | %s | %s |\n' "$(md "$name")" "$(md "$version")" "$(md "${license:-(none)}")" "$cls" "$direct" "$scope" >> "$WORK/$key.table"

    if reason="$(banned_reason "$name")"; then
      finding "$key" serious "Banned package \`$(md "$name")@$(md "$version")\` ($direct, $scope): $reason (Constraints section 2)"
    fi
    case "$cls" in
      copyleft)
        if [ "$shipped" = "yes" ]; then
          finding "$key" serious "Copyleft license \`$(md "$license")\` on \`$(md "$name")@$(md "$version")\` ($direct, shipped); incompatible with $PROJECT_LICENSE distribution"
        else
          finding "$key" warning "Copyleft license \`$(md "$license")\` on \`$(md "$name")@$(md "$version")\` ($direct, dev only); not shipped, but keep it out of runtime code"
        fi ;;
      weak-copyleft)
        finding "$key" warning "Weak copyleft license \`$(md "$license")\` on \`$(md "$name")@$(md "$version")\` ($direct, $scope); file-level copyleft, allowed if the package is not modified" ;;
      unknown|custom|missing)
        if [ "$shipped" = "yes" ]; then
          finding "$key" serious "License \`$(md "${license:-(none)}")\` on \`$(md "$name")@$(md "$version")\` ($direct, shipped) is $cls; a person must read the package's LICENSE file"
        else
          finding "$key" warning "License \`$(md "${license:-(none)}")\` on \`$(md "$name")@$(md "$version")\` ($direct, dev only) is $cls; a person must read the package's LICENSE file"
        fi ;;
    esac
    if [ "$source" = "git" ] || [ "$source" = "other" ]; then
      finding "$key" serious "\`$(md "$name")@$(md "$version")\` is not from the registry (source: $source); Git URLs and forks are not allowed (Constraints section 2)"
    fi
  done < "$WORK/$key.pkgs"

  # Same package at two or more versions.
  local dup versions n_dup=0
  while read -r dup; do
    [ -n "$dup" ] || continue
    n_dup=$((n_dup + 1))
    versions="$(awk -F'\t' -v n="$dup" '$1 == n && $6 != "workspace" { print $2 }' "$WORK/$key.pkgs" | sort -u | tr '\n' ' ')"
    finding "$key" warning "\`$(md "$dup")\` is present at several versions: $(md "$versions")"
  done < <(awk -F'\t' '$6 != "workspace" { print $1 "\t" $2 }' "$WORK/$key.pkgs" | sort -u | cut -f1 | uniq -d)

  meta "$key" total "$n_total"
  meta "$key" direct "$n_direct"
  meta "$key" shipped "$n_shipped"
  meta "$key" permissive "$n_perm"
  meta "$key" weak "$n_weak"
  meta "$key" copyleft "$n_copy"
  meta "$key" unknown "$((n_unknown + n_missing + n_custom))"
  meta "$key" dup "$n_dup"
  meta "$key" eco "$eco"
}

# check_direct_specs <repo-key> <file with name<TAB>kind<TAB>spec> [<package list>]
# With a package list, every direct dependency must appear in it; otherwise
# the lockfile is stale. Without one (install failed) the banned check still
# runs on package.json so a planted package is never missed.
check_direct_specs() {
  local key="$1" file="$2" pkgs="${3:-}" name kind spec reason
  while IFS=$'\t' read -r name kind spec; do
    [ -n "$name" ] || continue
    if [ -n "$pkgs" ]; then
      if ! grep -q -- "^$(printf '%s' "$name" | sed 's/[][\.*^$]/\\&/g')	" "$pkgs"; then
        finding "$key" serious "Direct dependency \`$(md "$name")@$(md "$spec")\` ($kind) is in package.json but not in the lockfile; run \`pnpm install\` and commit pnpm-lock.yaml"
        if reason="$(banned_reason "$name")"; then
          finding "$key" serious "Banned package \`$(md "$name")@$(md "$spec")\` (direct, in package.json): $reason (Constraints section 2)"
        fi
      fi
    elif reason="$(banned_reason "$name")"; then
      finding "$key" serious "Banned package \`$(md "$name")@$(md "$spec")\` (direct, in package.json): $reason (Constraints section 2)"
    fi
    case "$spec" in
      git+*|git:*|github:*|gitlab:*|bitbucket:*|http:*|https:*|ssh:*)
        finding "$key" serious "Direct dependency \`$(md "$name")\` is installed from a URL (\`$(md "$spec")\`); not allowed (Constraints section 2)" ;;
      workspace:*|link:*|file:*|catalog:*) ;;
      *)
        if ! printf '%s' "${spec#npm:*@}" | grep -Eq '^=?[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.+-]*)?$'; then
          finding "$key" warning "Direct dependency \`$(md "$name")\` uses the range \`$(md "$spec")\` ($kind); pin an exact version (Constraints section 2)"
        fi ;;
    esac
  done < "$file"
}

# ---------------------------------------------------------------------------
# pnpm repos
# ---------------------------------------------------------------------------
review_pnpm_repo() {
  local key="$1" dir="$2" rc
  init_repo "$key"
  meta "$key" path "$dir"

  if [ ! -f "$dir/package.json" ]; then
    finding "$key" serious "No package.json found; not a pnpm repo"
    meta "$key" audit "not run"
    return
  fi
  if [ ! -f "$dir/pnpm-lock.yaml" ]; then
    finding "$key" serious "No pnpm-lock.yaml; the lockfile must be committed"
  fi
  if [ ! -d "$dir/node_modules" ]; then
    finding "$key" warning "node_modules is missing; licenses were read from the lockfile and the pnpm store only. Run \`pnpm setup:dev\` in this repo to confirm"
  fi

  # Direct dependencies from package.json.
  if ! json_to_tsv package-json "$dir/package.json" > "$WORK/$key.direct" 2> "$WORK/$key.err"; then
    finding "$key" serious "Could not read package.json: $(md "$(tr -d '\r' < "$WORK/$key.err" | head -n 1)")"
    : > "$WORK/$key.direct"
  fi

  # All packages, then production-only packages to know which ones ship.
  rc=0
  (cd "$dir" && run_to pnpm licenses list --json > "$WORK/$key.lic.json" 2> "$WORK/$key.lic.err") || rc=$?
  local parse_rc=0
  json_to_tsv pnpm-licenses "$WORK/$key.lic.json" > "$WORK/$key.lic.tsv" 2> "$WORK/$key.err" || parse_rc=$?
  if [ "$rc" -eq 124 ]; then
    finding "$key" serious "\`pnpm licenses list\` timed out after ${TIMEOUT_SECS}s; no package list"
    return
  fi
  if [ "$parse_rc" -ne 0 ] || [ ! -s "$WORK/$key.lic.tsv" ]; then
    local why
    why="$(tr -d '\r' < "$WORK/$key.err" | head -n 1)"
    [ -n "$why" ] || why="$(tr -d '\r' < "$WORK/$key.lic.err" | grep -v '^$' | head -n 1)"
    finding "$key" serious "Packages are not installed, so licenses could not be listed. Run \`pnpm setup:dev\` in this repo. (\`pnpm licenses list\` exit $rc: $(md "${why:-no output}"))"
    meta "$key" audit "not run"
    check_direct_specs "$key" "$WORK/$key.direct"
    review_pnpm_audit "$key" "$dir"
    return
  fi

  rc=0
  (cd "$dir" && run_to pnpm licenses list --json --prod > "$WORK/$key.prod.json" 2> "$WORK/$key.prod.err") || rc=$?
  if ! json_to_tsv pnpm-licenses "$WORK/$key.prod.json" > "$WORK/$key.prod.tsv" 2> "$WORK/$key.err"; then
    finding "$key" warning "Could not list production packages separately (\`pnpm licenses list --prod\` exit $rc); every package is treated as shipped"
    cp "$WORK/$key.lic.tsv" "$WORK/$key.prod.tsv"
  fi

  local name version license direct shipped kind spec
  local -A is_direct=() is_prod=()
  while IFS=$'\t' read -r name kind spec; do
    [ -n "$name" ] && is_direct["$name"]=1
  done < "$WORK/$key.direct"
  while IFS=$'\t' read -r name version license; do
    [ -n "$name" ] && is_prod["$name@$version"]=1
  done < "$WORK/$key.prod.tsv"
  while IFS=$'\t' read -r name version license; do
    [ -n "$name" ] || continue
    if [ -n "${is_direct[$name]:-}" ]; then direct="direct"; else direct="indirect"; fi
    if [ -n "${is_prod[$name@$version]:-}" ]; then shipped="yes"; else shipped="no"; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$version" "$license" "$direct" "$shipped" "registry" >> "$WORK/$key.pkgs"
  done < "$WORK/$key.lic.tsv"
  sort -o "$WORK/$key.pkgs" "$WORK/$key.pkgs"
  analyze_packages "$key" "pnpm"
  check_direct_specs "$key" "$WORK/$key.direct" "$WORK/$key.pkgs"
  review_pnpm_audit "$key" "$dir"
}

review_pnpm_audit() {
  local key="$1" dir="$2" rc=0
  if [ "$OFFLINE" -eq 1 ]; then
    finding "$key" warning "WARNING: \`pnpm audit\` was skipped because --offline was given. Known security problems were NOT checked"
    meta "$key" audit "skipped (--offline)"
    return
  fi
  (cd "$dir" && run_to pnpm audit --json > "$WORK/$key.audit.json" 2> "$WORK/$key.audit.err") || rc=$?
  if [ "$rc" -eq 124 ]; then
    finding "$key" serious "Could not check: \`pnpm audit\` timed out after ${TIMEOUT_SECS}s"
    meta "$key" audit "could not check"
    return
  fi
  if ! json_to_tsv pnpm-audit "$WORK/$key.audit.json" > "$WORK/$key.audit.tsv" 2> "$WORK/$key.err"; then
    local why
    why="$(tr -d '\r' < "$WORK/$key.err" | head -n 1)"
    [ -n "$why" ] || why="$(tr -d '\r' < "$WORK/$key.audit.err" | grep -v '^$' | head -n 1)"
    finding "$key" serious "Could not check: \`pnpm audit\` did not return a result (exit $rc: $(md "${why:-no output}")). The audit service may be offline; rerun with network, or pass --offline to record the skip"
    meta "$key" audit "could not check"
    return
  fi
  local sev module id title vulnerable patched url scope versions
  local n_high=0 n_other=0
  while IFS=$'\t' read -r sev module id title vulnerable patched url scope versions; do
    [ -n "$sev" ] || continue
    [ "$patched" = "-" ] && patched="none"
    [ "$url" = "-" ] && url=""
    if [ "$sev" = "#meta" ]; then
      meta "$key" audit "checked: info $module, low $id, moderate $title, high $vulnerable, critical $patched"
      continue
    fi
    printf '| %s | `%s` | %s | %s | %s | %s | [%s](%s) |\n' "$sev" "$(md "$module")" "$(md "$versions")" "$scope" "$(md "$title")" "$(md "$patched")" "$(md "$id")" "$url" >> "$WORK/$key.audit"
    case "$sev" in
      high|critical)
        n_high=$((n_high + 1))
        finding "$key" serious "Security advisory ($sev) in \`$(md "$module")@$(md "$versions")\` ($scope): $(md "$title") ([$(md "$id")]($url)); fixed in $(md "$patched")" ;;
      *)
        n_other=$((n_other + 1))
        finding "$key" warning "Security advisory ($sev) in \`$(md "$module")@$(md "$versions")\` ($scope): $(md "$title") ([$(md "$id")]($url)); fixed in $(md "$patched")" ;;
    esac
  done < "$WORK/$key.audit.tsv"
}

# ---------------------------------------------------------------------------
# Cargo repo
# ---------------------------------------------------------------------------
review_cargo_repo() {
  local key="$1" dir="$2" rc=0
  init_repo "$key"
  meta "$key" path "$dir"

  if [ ! -f "$dir/Cargo.toml" ]; then
    finding "$key" serious "No Cargo.toml found; not a Cargo repo"
    return
  fi
  if [ ! -f "$dir/Cargo.lock" ]; then
    finding "$key" serious "No Cargo.lock; the lockfile must be committed"
  fi

  local extra=()
  [ "$OFFLINE" -eq 1 ] && extra+=(--offline)
  (cd "$dir" && run_to cargo metadata --format-version 1 --locked "${extra[@]+"${extra[@]}"}" > "$WORK/$key.meta.json" 2> "$WORK/$key.meta.err") || rc=$?
  if [ "$rc" -eq 124 ]; then
    finding "$key" serious "\`cargo metadata\` timed out after ${TIMEOUT_SECS}s; no package list"
    review_cargo_audit "$key" "$dir"
    return
  fi
  if ! json_to_tsv cargo-metadata "$WORK/$key.meta.json" > "$WORK/$key.meta.tsv" 2> "$WORK/$key.err"; then
    local why
    why="$(tr -d '\r' < "$WORK/$key.meta.err" | grep -i 'error' | head -n 1)"
    [ -n "$why" ] || why="$(tr -d '\r' < "$WORK/$key.err" | head -n 1)"
    finding "$key" serious "\`cargo metadata --locked\` failed (exit $rc: $(md "${why:-no output}")); no package list. Run \`make setup\` in this repo"
    review_cargo_audit "$key" "$dir"
    return
  fi

  grep -v $'^#dep\t' "$WORK/$key.meta.tsv" | sort > "$WORK/$key.pkgs" || true
  grep $'^#dep\t' "$WORK/$key.meta.tsv" | cut -f2- > "$WORK/$key.cdeps" || true
  analyze_packages "$key" "cargo"

  local name req kind source reason
  while IFS=$'\t' read -r name req kind source; do
    [ -n "$name" ] || continue
    if ! grep -q -- "^$(printf '%s' "$name" | sed 's/[][\.*^$]/\\&/g')	" "$WORK/$key.pkgs"; then
      finding "$key" serious "Direct dependency \`$(md "$name")\` is in Cargo.toml but not in the resolved package list; the lockfile may be stale"
      if reason="$(banned_reason "$name")"; then
        finding "$key" serious "Banned package \`$(md "$name")\` (direct, in Cargo.toml): $reason (Constraints section 2)"
      fi
    fi
    case "$source" in
      git+*) finding "$key" serious "Direct dependency \`$(md "$name")\` comes from Git (\`$(md "$source")\`); not allowed (Constraints section 2)" ;;
      ""|-|path*) ;;
      *)
        case "$req" in
          =*) ;;
          *) finding "$key" warning "Direct dependency \`$(md "$name")\` uses the range \`$(md "$req")\` ($kind); pin an exact version with \`=\` (Constraints section 2)" ;;
        esac ;;
    esac
  done < "$WORK/$key.cdeps"

  review_cargo_audit "$key" "$dir"
}

review_cargo_audit() {
  local key="$1" dir="$2" rc=0
  if [ "$HAVE_CARGO_AUDIT" -eq 0 ]; then
    finding "$key" serious "Missing tool: \`cargo-audit\` is not installed, so RustSec advisories were NOT checked. Install it with \`cargo install cargo-audit --locked\` and rerun"
    meta "$key" audit "missing tool (cargo-audit)"
    return
  fi
  if [ "$OFFLINE" -eq 1 ]; then
    finding "$key" warning "WARNING: \`cargo audit\` was skipped because --offline was given. Known security problems were NOT checked"
    meta "$key" audit "skipped (--offline)"
    return
  fi
  (cd "$dir" && run_to cargo audit --json > "$WORK/$key.audit.json" 2> "$WORK/$key.audit.err") || rc=$?
  if [ "$rc" -eq 124 ]; then
    finding "$key" serious "Could not check: \`cargo audit\` timed out after ${TIMEOUT_SECS}s"
    meta "$key" audit "could not check"
    return
  fi
  if ! json_to_tsv cargo-audit "$WORK/$key.audit.json" > "$WORK/$key.audit.tsv" 2> "$WORK/$key.err"; then
    local why
    why="$(tr -d '\r' < "$WORK/$key.audit.err" | grep -i 'error' | head -n 1)"
    [ -n "$why" ] || why="$(tr -d '\r' < "$WORK/$key.err" | head -n 1)"
    finding "$key" serious "Could not check: \`cargo audit\` did not return a result (exit $rc: $(md "${why:-no output}")). The advisory database may be unreachable; rerun with network, or pass --offline to record the skip"
    meta "$key" audit "could not check"
    return
  fi
  local type name version id title url cvss patched n_vuln=0 n_warn=0
  while IFS=$'\t' read -r type name version id title url cvss patched; do
    [ -n "$type" ] || continue
    if [ "$type" = "#meta" ]; then
      continue
    fi
    [ "$id" = "-" ] && id=""
    [ "$title" = "-" ] && title=""
    [ "$url" = "-" ] && url=""
    [ "$cvss" = "-" ] && cvss=""
    [ "$patched" = "-" ] && patched=""
    case "$type" in
      vulnerability)
        n_vuln=$((n_vuln + 1))
        printf '| vulnerability | `%s` | %s | shipped or dev | %s | %s | [%s](%s) |\n' "$(md "$name")" "$(md "$version")" "$(md "$title")" "$(md "${patched:-none}")" "$(md "$id")" "$url" >> "$WORK/$key.audit"
        finding "$key" serious "RustSec vulnerability in \`$(md "$name")@$(md "$version")\`: $(md "$title") ([$(md "$id")]($url)); fixed in ${patched:-no fixed version}. RustSec gives no severity level, so every vulnerability counts as serious${cvss:+ (CVSS $(md "$cvss"))}" ;;
      *)
        n_warn=$((n_warn + 1))
        printf '| %s | `%s` | %s | shipped or dev | %s | - | %s |\n' "${type#warning:}" "$(md "$name")" "$(md "$version")" "$(md "${title:-no advisory text}")" "$( [ -n "$id" ] && printf '[%s](%s)' "$(md "$id")" "$url" || printf -- '-')" >> "$WORK/$key.audit"
        finding "$key" warning "RustSec ${type#warning:} warning for \`$(md "$name")@$(md "$version")\`${title:+: $(md "$title")}${id:+ ([$(md "$id")]($url))}" ;;
    esac
  done < "$WORK/$key.audit.tsv"
  meta "$key" audit "checked: $n_vuln vulnerabilities, $n_warn warnings"
}

# ---------------------------------------------------------------------------
# Run
# ---------------------------------------------------------------------------
echo "dependency-review: contracts ($CONTRACTS_DIR)" >&2
review_cargo_repo contracts "$CONTRACTS_DIR"
echo "dependency-review: sdk ($SDK_DIR)" >&2
review_pnpm_repo sdk "$SDK_DIR"
echo "dependency-review: api ($API_DIR)" >&2
review_pnpm_repo api "$API_DIR"
echo "dependency-review: web ($WEB_DIR)" >&2
review_pnpm_repo web "$WEB_DIR"

# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------
count_lines() { if [ -s "$1" ]; then grep -c '' "$1"; else echo 0; fi; }

if [ "$SERIOUS_TOTAL" -gt 0 ]; then
  VERDICT="FAIL"
else
  VERDICT="PASS"
fi

{
  echo "# Dependency and license review"
  echo
  echo "Generated $(date -u +'%Y-%m-%d %H:%M UTC') by \`scripts/dependency-review.sh\` (task H-10). Project license: $PROJECT_LICENSE (D-025)."
  echo
  echo "## Verdict: $VERDICT"
  echo
  if [ "$VERDICT" = "FAIL" ]; then
    echo "$SERIOUS_TOTAL serious finding(s) and $WARN_TOTAL warning(s). Serious findings must be resolved or accepted in writing before release."
  else
    echo "No serious finding. $WARN_TOTAL warning(s) to review."
  fi
  echo
  echo "Serious means: a banned package at any depth, a copyleft, unknown, missing or custom license in a shipped dependency, a high or critical advisory, an audit service that could not be reached, a repo that is not installed, or a missing tool."
  echo
  echo "| Repo | Packages | Direct | Shipped | Permissive | Weak copyleft | Copyleft | Unknown | Duplicates | Audit | Serious | Warnings |"
  echo "|---|---|---|---|---|---|---|---|---|---|---|---|"
  for key in contracts sdk api web; do
    printf '| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |\n' \
      "$key" "$(get_meta "$key" total)" "$(get_meta "$key" direct)" "$(get_meta "$key" shipped)" \
      "$(get_meta "$key" permissive)" "$(get_meta "$key" weak)" "$(get_meta "$key" copyleft)" "$(get_meta "$key" unknown)" \
      "$(get_meta "$key" dup)" "$(md "$(get_meta "$key" audit)")" "$(count_lines "$WORK/$key.serious")" "$(count_lines "$WORK/$key.warn")"
  done
  echo
  echo "## Tools"
  echo
  echo "| Tool | Status |"
  echo "|---|---|"
  cat "$TOOL_LINES"
  echo
  echo "## How licenses are judged"
  echo
  echo "- Permissive: MIT, Apache-2.0, BSD, ISC, 0BSD, Unlicense, CC0, Zlib, BlueOak, Unicode and similar."
  echo "- Weak copyleft (warning): MPL, EPL, CDDL. File-level terms; allowed when the package is not modified."
  echo "- Copyleft (serious when shipped): GPL, AGPL, LGPL, SSPL, EUPL, CC-BY-SA, OSL, CPAL and similar."
  echo "- Unknown, missing or custom (serious when shipped): no license field, an id not on the lists above, or \`SEE LICENSE IN ...\`."
  echo "- \`A OR B\`: the best option counts. \`A AND B\`: the worst part counts. \`A/B\` is read as OR. \`WITH exception\` is judged by the base license."
  echo "- Shipped: for pnpm, a production dependency at that exact version; for Cargo, reachable from the workspace through normal (not dev or build) dependencies."
  echo
  for key in contracts sdk api web; do
    echo "## $key"
    echo
    echo "Path: \`$(md "$(get_meta "$key" path)")\`"
    echo
    echo "| Measure | Value |"
    echo "|---|---|"
    echo "| Ecosystem | $(get_meta "$key" eco) |"
    echo "| Packages (excluding this repo) | $(get_meta "$key" total) |"
    echo "| Direct | $(get_meta "$key" direct) |"
    echo "| Shipped | $(get_meta "$key" shipped) |"
    echo "| Permissive / weak copyleft / copyleft / unknown | $(get_meta "$key" permissive) / $(get_meta "$key" weak) / $(get_meta "$key" copyleft) / $(get_meta "$key" unknown) |"
    echo "| Packages at several versions | $(get_meta "$key" dup) |"
    echo "| Security audit | $(md "$(get_meta "$key" audit)") |"
    echo "| Serious findings | $(count_lines "$WORK/$key.serious") |"
    echo "| Warnings | $(count_lines "$WORK/$key.warn") |"
    echo
    echo "### Serious findings"
    echo
    if [ -s "$WORK/$key.serious" ]; then cat "$WORK/$key.serious"; else echo "None."; fi
    echo
    echo "### Warnings"
    echo
    if [ -s "$WORK/$key.warn" ]; then cat "$WORK/$key.warn"; else echo "None."; fi
    echo
    if [ -s "$WORK/$key.audit" ]; then
      echo "### Security advisories"
      echo
      echo "| Severity | Package | Version | Scope | Title | Fixed in | Advisory |"
      echo "|---|---|---|---|---|---|---|"
      cat "$WORK/$key.audit"
      echo
    fi
    echo "### Packages"
    echo
    if [ -s "$WORK/$key.table" ]; then
      echo "<details><summary>$(get_meta "$key" total) packages with version and license</summary>"
      echo
      echo "| Package | Version | License | Class | Scope | Shipped |"
      echo "|---|---|---|---|---|---|"
      cat "$WORK/$key.table"
      echo
      echo "</details>"
    else
      echo "No package list (see the findings above)."
    fi
    echo
  done
} > "$OUT"

echo "dependency-review: $VERDICT ($SERIOUS_TOTAL serious, $WARN_TOTAL warnings). Report: $OUT" >&2
if [ "$SERIOUS_TOTAL" -gt 0 ]; then
  echo "dependency-review: serious findings:" >&2
  for key in contracts sdk api web; do
    if [ -s "$WORK/$key.serious" ]; then
      sed "s/^- /  [$key] /" "$WORK/$key.serious" >&2
    fi
  done
  exit 1
fi
exit 0
