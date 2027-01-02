#!/usr/bin/env bash
# Repeatable release build of the Proviso org contract. Task: C-20.
#
# Builds contracts/org into org.wasm inside a pinned container, from a clean
# copy of a git commit, and prints the SHA-256 of the result plus every tool
# version used. Two people on two machines who run this on the same commit
# must get the same hash. That hash is the "code hash" sellers and the SDK
# compare against (ARCHITECTURE.md 5.1): Soroban identifies contract code by
# the SHA-256 of the wasm file's bytes, so `sha256sum org.wasm` is the value
# that `stellar contract upload` returns and the ledger stores.
#
# Usage
#   scripts/build-release.sh [--ref <git ref>] [--out <dir>] [--verify <sha256>]
#
#   --ref <git ref>   Commit, tag or branch to build. Default: HEAD.
#                     Only committed files are built (git archive); untracked
#                     files, local caches and uncommitted edits cannot leak in.
#   --out <dir>       Where to write org.wasm, checksums.txt and build-info.txt.
#                     Default: build/release (ignored by git).
#   --verify <sha256> Exit 1 unless the built wasm has exactly this hash.
#                     Use this to confirm a published release hash.
#
# Exit codes: 0 built (and verified, if asked); 1 build failed or hash
# mismatch; 2 Docker, git or usage problem.
#
# How someone else reruns and compares
#   1. Install Docker (Docker Desktop on macOS or Windows, docker engine on
#      Linux). Nothing else is needed: Rust and the Stellar CLI live in the
#      image, which is pinned below by content digest.
#   2. git clone the repo and check out the release tag.
#   3. scripts/build-release.sh --ref <tag> --verify <hash from checksums.txt>
#   The script prints "wasm sha256: <hash>" and writes checksums.txt in the
#   `sha256sum -c` format. A non-zero exit means the bytes differ.
#
# Why the same result on macOS, Linux and Windows
#   The host only runs git and docker. Everything that can change the bytes
#   (rustc, cargo, the Stellar CLI, wasm-opt, libc, file paths, the cargo
#   registry cache, the target directory) is inside the container. The source
#   is copied in with `docker cp` from a `git archive` stream, so there are no
#   bind mounts, no host paths and no host UID problems. The build always runs
#   with `--platform linux/amd64`: on an Apple Silicon or other arm64 host the
#   container is emulated (slower, same bytes). Without that flag Docker would
#   pick the arm64 variant of the image, which has a different digest and a
#   different rustc binary, and the hash would not be comparable.
#
# What is pinned and why this image
#   Image: the official Stellar CLI image, single-architecture linux/amd64
#   manifest, referenced by digest (a tag is mutable; a digest is not).
#   It was chosen over "rust:<version> + cargo install stellar-cli" because
#   it is what SEP-58 (contract build verification) expects in `bldimg`,
#   it ships the wasm32v1-none target and a CLI built from a pinned commit,
#   and it bakes RUSTUP_TOOLCHAIN so the repo's rust-toolchain.toml
#   (channel = "stable", not yet an exact pin) cannot switch the toolchain
#   mid-build. The script also passes RUSTUP_TOOLCHAIN explicitly and fails
#   if rustc or stellar inside the container report a different version.
#   Rust version: constant RUST_VERSION below, checked against rustc. The
#   toolchain pin belongs in rust-toolchain.toml as well; that file is
#   outside this change and should be set to channel = "1.100.1" in a
#   follow-up so `make check` and this build use the same compiler.
#   Stellar CLI: constant STELLAR_CLI_VERSION below, checked against
#   `stellar --version`.
#   Dependencies: `--locked` makes cargo refuse to change Cargo.lock.
#
# Other determinism measures
#   SOURCE_DATE_EPOCH is set to the commit time of the built commit, so any
#   tool that honours it embeds the same timestamp on every rerun.
#   CARGO_BUILD_RUSTFLAGS adds --remap-path-prefix for /source (the copied
#   repo) and CARGO_HOME, so no absolute build path ends up in the wasm. The
#   Stellar CLI merges these with its own remap of the registry source path;
#   it would skip its remap if RUSTFLAGS were set, so RUSTFLAGS is not used.
#   CARGO_TARGET_DIR and CARGO_HOME are inside the container and are
#   discarded with it, so nothing is cached between builds.
#   The CLI writes `cliver` plus our `--meta` entries into the wasm's
#   contractmetav0 section; they are part of the hashed bytes, so a verifier
#   must use this script (or the same --meta values) to get the same hash.
#
# Not done here (follow-ups)
#   spec.json (ARCHITECTURE.md 3 lists it with org.wasm and checksums.txt)
#   is task C-03's `make generate`. SEP-58 `source_sha256` is not embedded
#   because its value depends on git's archive bytes; add it when C-21
#   records the release.
#
# Sources (checked 2027-01-01)
#   Stellar CLI `contract build` flags (--locked, --out-dir, --meta, --package,
#   --manifest-path, --optimize default true, --image container mode):
#   https://developers.stellar.org/docs/tools/cli/stellar-cli
#   Stellar CLI v30.1.0 build.rs: runs `cargo rustc --locked --crate-type=cdylib
#   --target=wasm32v1-none --release`, requires overflow-checks = true, adds
#   `--remap-path-prefix=$CARGO_HOME/registry/src=` through CARGO_BUILD_RUSTFLAGS,
#   skips that remap when RUSTFLAGS is set, writes `cliver` into contractmetav0:
#   https://github.com/stellar/stellar-cli/blob/v30.1.0/cmd/soroban-cli/src/commands/contract/build.rs
#   Stellar CLI releases (30.1.0 on 2026-12-15; 25.2.0 forwards --locked;
#   26.1.0 makes wasm optimisation the default; 26.0.0 publishes Docker images):
#   https://github.com/stellar/stellar-cli/releases
#   Official image, tag scheme, UID 1000 user `stellar`, WORKDIR /source,
#   ENTRYPOINT stellar, baked RUSTUP_TOOLCHAIN, CARGO_HOME=/stellar/.cargo,
#   per-arch digest is "the only stable reference":
#   https://hub.docker.com/r/stellar/stellar-cli and
#   https://github.com/stellar/stellar-cli-docker
#   Digest below read from the Docker Hub registry API on 2027-01-01: tag
#   30.1.0-rust1.100.1-slim-trixie-amd64-0 is an OCI index whose only
#   linux/amd64 image manifest is sha256:e52b73bd... (config ENV confirms
#   RUST_VERSION=1.100.1, RUSTUP_TOOLCHAIN=1.100.1, base
#   docker.io/library/rust:1.100.1-slim-trixie, image version 30.1.0).
#   SEP-58 v0.6.0 (updated 2026-07-15): bldimg must be a single-architecture
#   digest, export RUSTUP_TOOLCHAIN, use --locked, compare sha256 of the
#   rebuilt wasm:
#   https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0058.md
#   Wasm hash is SHA-256 of the file bytes:
#   https://developers.stellar.org/docs/build/guides/transactions/install-wasm-bytecode
#   Official Rust image tags (1.101.0 is current; the CLI image uses 1.100.1):
#   https://hub.docker.com/_/rust
set -euo pipefail

# ---- pins -------------------------------------------------------------------
STELLAR_CLI_VERSION="30.1.0"
RUST_VERSION="1.100.1"
IMAGE_NAME="docker.io/stellar/stellar-cli"
IMAGE_TAG="${STELLAR_CLI_VERSION}-rust${RUST_VERSION}-slim-trixie-amd64-0"
IMAGE_DIGEST="sha256:e52b73bd1ddd4509663ce0ce9f962801361076af62e6a474dab2f271f49c6ca5"
IMAGE="${IMAGE_NAME}:${IMAGE_TAG}@${IMAGE_DIGEST}"
PLATFORM="linux/amd64"

# ---- what to build ----------------------------------------------------------
PACKAGE="proviso-org"
MANIFEST="contracts/org/Cargo.toml"
WASM_FILE="proviso_org.wasm"   # cargo output name: package name with - as _
RELEASE_WASM="org.wasm"        # release file name, ARCHITECTURE.md 3

usage() {
  sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
  echo "error: $*" >&2
  exit 2
}

# ---- arguments --------------------------------------------------------------
REF="HEAD"
OUT_DIR=""
VERIFY=""
while [ $# -gt 0 ]; do
  case "$1" in
    --ref)
      [ $# -ge 2 ] || die "--ref needs a git ref"
      REF="$2"
      shift 2
      ;;
    --out)
      [ $# -ge 2 ] || die "--out needs a directory"
      OUT_DIR="$2"
      shift 2
      ;;
    --verify)
      [ $# -ge 2 ] || die "--verify needs a sha256 hash"
      VERIFY="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      usage >&2
      die "unknown argument: $1"
      ;;
  esac
done

if [ -n "$VERIFY" ]; then
  VERIFY="$(printf '%s' "$VERIFY" | tr '[:upper:]' '[:lower:]')"
  VERIFY="${VERIFY#sha256:}"
  case "$VERIFY" in
    *[!0-9a-f]*|"") die "--verify expects 64 hex characters, got: $VERIFY" ;;
  esac
  [ "${#VERIFY}" -eq 64 ] || die "--verify expects 64 hex characters, got ${#VERIFY}"
fi

# ---- host tools -------------------------------------------------------------
command -v git >/dev/null 2>&1 || die "git is not installed"

if ! command -v docker >/dev/null 2>&1; then
  echo "error: docker is not installed or not on PATH." >&2
  echo "The release build runs inside a pinned container so that everyone gets" >&2
  echo "the same bytes. Install Docker Desktop (macOS, Windows) or docker engine" >&2
  echo "(Linux), then rerun. See the header of this script." >&2
  exit 2
fi
if ! docker info >/dev/null 2>&1; then
  echo "error: docker is installed but the daemon is not reachable." >&2
  echo "Start Docker, then rerun." >&2
  exit 2
fi

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "$REPO_ROOT is not a git work tree"

COMMIT="$(git rev-parse --verify --quiet "${REF}^{commit}")" \
  || die "cannot resolve git ref: $REF"
SOURCE_DATE_EPOCH="$(git log -1 --format=%ct "$COMMIT")"
export SOURCE_DATE_EPOCH

if [ "$COMMIT" = "$(git rev-parse HEAD)" ] && [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "warning: the work tree has uncommitted changes. They are NOT built;" >&2
  echo "         only commit $COMMIT is." >&2
fi

if [ -z "$OUT_DIR" ]; then
  OUT_DIR="$REPO_ROOT/build/release"
fi
mkdir -p "$OUT_DIR"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$1" | sed 's/.*= //'
  else
    die "no sha256sum, shasum or openssl on the host"
  fi
}

# ---- temp files and cleanup -------------------------------------------------
WORK="$(mktemp -d)"
CONTAINER="proviso-release-$(date +%s)-$$"
cleanup() {
  docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
  rm -rf "$WORK"
}
trap cleanup EXIT

echo "== host"
echo "repo:      $REPO_ROOT"
echo "ref:       $REF"
echo "commit:    $COMMIT"
echo "epoch:     $SOURCE_DATE_EPOCH (SOURCE_DATE_EPOCH = commit time)"
echo "platform:  $PLATFORM"
echo "image:     $IMAGE"
echo "git:       $(git --version)"
echo "docker:    $(docker --version)"

# ---- image ------------------------------------------------------------------
echo "== pulling image (skipped if present)"
docker pull --platform "$PLATFORM" "$IMAGE" >/dev/null
PULLED_DIGEST="$(docker image inspect --format '{{index .RepoDigests 0}}' "$IMAGE" 2>/dev/null || true)"
case "$PULLED_DIGEST" in
  *"@${IMAGE_DIGEST}") ;;
  *) echo "warning: could not confirm the image digest locally (got '${PULLED_DIGEST}')" >&2 ;;
esac

# ---- build script that runs inside the container ----------------------------
# Runs as the image's user (stellar, UID 1000) with its HOME, CARGO_HOME and
# RUSTUP_HOME. It never touches the host. Sources are read from /source.
INNER="$(cat <<'INNER_EOF'
set -euo pipefail
cd /source

echo "== tool versions (inside container)"
echo "rustc:         $(rustc --version)"
echo "cargo:         $(cargo --version)"
echo "rustup:        $(rustup --version 2>/dev/null | sed -n 1p || echo unavailable)"
echo "toolchain:     ${RUSTUP_TOOLCHAIN:-unset}"
echo "stellar:       $(stellar --version | sed -n 1p)"
echo "wasm target:   wasm32v1-none"
echo "SOURCE_DATE_EPOCH: $SOURCE_DATE_EPOCH"

case "$(rustc --version)" in
  "rustc ${EXPECTED_RUST_VERSION} "*) ;;
  *) echo "error: rustc is not ${EXPECTED_RUST_VERSION}; the image pin is wrong" >&2; exit 1 ;;
esac
case "$(stellar --version | sed -n 1p)" in
  "stellar ${EXPECTED_CLI_VERSION}"*) ;;
  *) echo "error: stellar is not ${EXPECTED_CLI_VERSION}; the image pin is wrong" >&2; exit 1 ;;
esac

export CARGO_TARGET_DIR=/stellar/target
export CARGO_BUILD_RUSTFLAGS="--remap-path-prefix=/source=/proviso-contracts --remap-path-prefix=${CARGO_HOME}=/cargo"
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS

echo "== stellar contract build"
stellar contract build \
  --locked \
  --manifest-path "$BUILD_MANIFEST" \
  --package "$BUILD_PACKAGE" \
  --out-dir /stellar/out \
  --meta "bldimg=${BUILD_IMAGE}" \
  --meta "bldopt=--locked" \
  --meta "bldopt=--manifest-path=${BUILD_MANIFEST}" \
  --meta "bldopt=--package=${BUILD_PACKAGE}"

test -f "/stellar/out/${BUILD_WASM_FILE}" || { echo "error: /stellar/out/${BUILD_WASM_FILE} was not produced" >&2; exit 1; }
echo "container wasm sha256: $(sha256sum "/stellar/out/${BUILD_WASM_FILE}" | cut -d' ' -f1)"
INNER_EOF
)"

# ---- run --------------------------------------------------------------------
echo "== creating container"
docker create \
  --platform "$PLATFORM" \
  --name "$CONTAINER" \
  --entrypoint bash \
  -e "SOURCE_DATE_EPOCH=$SOURCE_DATE_EPOCH" \
  -e "RUSTUP_TOOLCHAIN=$RUST_VERSION" \
  -e "EXPECTED_RUST_VERSION=$RUST_VERSION" \
  -e "EXPECTED_CLI_VERSION=$STELLAR_CLI_VERSION" \
  -e "BUILD_IMAGE=$IMAGE" \
  -e "BUILD_MANIFEST=$MANIFEST" \
  -e "BUILD_PACKAGE=$PACKAGE" \
  -e "BUILD_WASM_FILE=$WASM_FILE" \
  "$IMAGE" -c "$INNER" >/dev/null

echo "== copying clean source of $COMMIT into the container"
git archive --format=tar "$COMMIT" | docker cp - "$CONTAINER:/source"

echo "== building"
LOG="$WORK/build.log"
BUILD_STATUS=0
docker start --attach "$CONTAINER" 2>&1 | tee "$LOG" || BUILD_STATUS=$?
if [ "$BUILD_STATUS" -eq 0 ]; then
  BUILD_STATUS="$(docker inspect --format '{{.State.ExitCode}}' "$CONTAINER")"
fi
if [ "$BUILD_STATUS" != "0" ]; then
  echo "error: build failed inside the container (exit $BUILD_STATUS)" >&2
  exit 1
fi

docker cp "$CONTAINER:/stellar/out/$WASM_FILE" "$OUT_DIR/$RELEASE_WASM"

# ---- hash, record, verify ---------------------------------------------------
HASH="$(sha256_file "$OUT_DIR/$RELEASE_WASM")"
CONTAINER_HASH="$(sed -n 's/^container wasm sha256: //p' "$LOG" | tail -n 1)"
if [ -n "$CONTAINER_HASH" ] && [ "$CONTAINER_HASH" != "$HASH" ]; then
  echo "error: hash inside the container ($CONTAINER_HASH) differs from the copied file ($HASH)" >&2
  exit 1
fi

printf '%s  %s\n' "$HASH" "$RELEASE_WASM" > "$OUT_DIR/checksums.txt"
{
  echo "commit: $COMMIT"
  echo "ref: $REF"
  echo "source_date_epoch: $SOURCE_DATE_EPOCH"
  echo "platform: $PLATFORM"
  echo "image: $IMAGE"
  echo "stellar_cli: $STELLAR_CLI_VERSION"
  echo "rust: $RUST_VERSION"
  echo "wasm_sha256: $HASH"
  echo "host_docker: $(docker --version)"
  echo "host_git: $(git --version)"
  echo "---- container log ----"
  cat "$LOG"
} > "$OUT_DIR/build-info.txt"

echo "== result"
echo "wasm:          $OUT_DIR/$RELEASE_WASM"
echo "wasm sha256:   $HASH"
echo "checksums:     $OUT_DIR/checksums.txt"
echo "build info:    $OUT_DIR/build-info.txt"

if [ -n "$VERIFY" ]; then
  if [ "$HASH" = "$VERIFY" ]; then
    echo "verify:        OK, hash matches"
  else
    echo "verify:        MISMATCH" >&2
    echo "  expected $VERIFY" >&2
    echo "  built    $HASH" >&2
    exit 1
  fi
fi
