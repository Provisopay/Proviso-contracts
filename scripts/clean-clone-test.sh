#!/usr/bin/env bash
# Clean-clone test. Task: W-02 (Proviso-contracts issue #16).
#
# Proves that a person on a fresh Linux machine can set up Proviso-contracts
# and Proviso-sdk with one command each, using only the tools the two READMEs
# ask for. Everything runs inside a throwaway Docker container: no volume,
# no host file, no host environment, no login of any kind reaches it.
#
# Usage
#   scripts/clean-clone-test.sh [options] 2>&1 | tee clean-clone.log
#
# Options
#   --ref-contracts <ref>  Branch, tag or commit of Proviso-contracts (default: main)
#   --ref-sdk <ref>        Branch, tag or commit of Proviso-sdk (default: main)
#   --platform <p>         Passed to `docker run --platform`, for example
#                          linux/amd64 or linux/arm64 (default: the host's)
#   --break <step>         Inject a bad command into one step to prove a
#                          failure is reported clearly. Steps are listed below
#   -h, --help             Show this text
#
# Exit codes
#   0  both repos set up and checked
#   2  Docker missing or not running on the host, or bad arguments
#   other: the exit code of the step that failed; its name is printed
#
# Steps, in order (names for --break)
#   apt, rustup, node, clone-contracts, contracts-setup, contracts-check,
#   clone-sdk, pnpm, sdk-setup, sdk-check
#
# Image: debian:bookworm-slim, pinned by exact tag.
#   Chosen over ubuntu:24.04 because it is smaller (fewer tools already
#   present, so the test proves more), its glibc 2.36 satisfies Node 22's
#   minimum (2.28), Debian 12 is supported until 2028, and the codename tag
#   never moves to a different major release. The tag still receives point
#   updates; pin a digest with `docker pull` output if byte-for-byte
#   repeatability is ever needed.
#
# Pins (change only here)
#   RUSTUP_VERSION  rustup installer, verified against its .sha256 from the
#                   same origin. The Rust toolchain itself is NOT pinned here:
#                   rust-toolchain.toml in the contracts repo drives it, as the
#                   README promises ("installs itself").
#   NODE_VERSION    Node 22 LTS tarball from nodejs.org, verified against
#                   SHASUMS256.txt from the same origin.
#   pnpm            Not pinned here. Read from the `packageManager` field of
#                   the cloned SDK's package.json (pnpm@10.28.0 on main today)
#                   and installed through corepack, which ships with Node 22.
#
# Findings to report in the pull request: tools the READMEs do not mention
# but a fresh Debian needs before the documented commands work.
#   ca-certificates  curl and git cannot reach HTTPS hosts without it
#   curl             to download rustup and Node (the READMEs only link to them)
#   git              the README clone commands assume it
#   build-essential  a C compiler and linker: rustup needs `cc` to link, and
#                    the Cargo.lock contains the `cc` crate
#   tar + gzip       to unpack the Node tarball (present in the image already)
#   corepack         the chosen way to get the pinned pnpm; the SDK README
#                    only links to pnpm's install page
# Everything else installed is what the READMEs ask for: rustup, Python 3,
# make, Node 22, pnpm.
set -euo pipefail

IMAGE="debian:bookworm-slim"
RUSTUP_VERSION="1.29.4"
NODE_VERSION="22.24.0"
CONTRACTS_URL="https://github.com/Provisopay/Proviso-contracts.git"
SDK_URL="https://github.com/Provisopay/Proviso-sdk.git"
STEPS="apt rustup node clone-contracts contracts-setup contracts-check clone-sdk pnpm sdk-setup sdk-check"

ref_contracts="main"
ref_sdk="main"
platform=""
break_step=""

usage() {
  sed -n '2,/^set -euo pipefail$/{/^set -euo pipefail$/d;s/^# \{0,1\}//;p}' "$0"
}

die_usage() {
  echo "clean-clone-test: $1" >&2
  echo "Run with --help for usage." >&2
  exit 2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --ref-contracts) [[ $# -ge 2 ]] || die_usage "--ref-contracts needs a value"; ref_contracts="$2"; shift 2 ;;
    --ref-sdk)       [[ $# -ge 2 ]] || die_usage "--ref-sdk needs a value"; ref_sdk="$2"; shift 2 ;;
    --platform)      [[ $# -ge 2 ]] || die_usage "--platform needs a value"; platform="$2"; shift 2 ;;
    --break)         [[ $# -ge 2 ]] || die_usage "--break needs a step name"; break_step="$2"; shift 2 ;;
    -h|--help)       usage; exit 0 ;;
    *)               die_usage "unknown argument: $1" ;;
  esac
done

if [[ -n "$break_step" ]]; then
  case " $STEPS " in
    *" $break_step "*) ;;
    *) die_usage "--break: unknown step '$break_step'. Steps: $STEPS" ;;
  esac
fi

if ! command -v docker >/dev/null 2>&1; then
  echo "clean-clone-test: Docker is not installed on this machine." >&2
  echo "Install Docker (https://docs.docker.com/get-docker/) and run again." >&2
  exit 2
fi
if ! docker_server="$(docker version --format '{{.Server.Version}}' 2>/dev/null)" || [[ -z "$docker_server" ]]; then
  echo "clean-clone-test: Docker is installed but its daemon is not reachable." >&2
  echo "Start Docker and run again." >&2
  exit 2
fi

# Everything below runs inside the container as root. It is passed as one
# argument to bash -c, so no file is mounted and stdin stays closed.
# Single-quoted: nothing is expanded on the host. Settings arrive as PROVISO_*
# environment variables, listed explicitly in the docker run call.
read -r -d '' INNER <<'INNER_EOF' || true
set -euo pipefail
set -E
export DEBIAN_FRONTEND=noninteractive
export COREPACK_ENABLE_DOWNLOAD_PROMPT=0
export CI=true

STEP="start"
STEP_T0=$SECONDS
on_error() {
  local code=$?
  echo
  echo "FAILED: step '$STEP' exited with code $code after $((SECONDS - STEP_T0))s." >&2
  if [[ "$PROVISO_BREAK" == "$STEP" ]]; then
    echo "This failure was requested with --break $STEP. The report above is what a real failure looks like." >&2
  fi
  exit "$code"
}
trap on_error ERR

step() {
  STEP="$1"; shift
  STEP_T0=$SECONDS
  echo
  echo "==> step: $STEP"
  if [[ "$PROVISO_BREAK" == "$STEP" ]]; then
    echo "    --break: replacing this step with a command that does not exist"
    set -- bash -c 'proviso-deliberately-broken-command --fail'
  fi
  "$@"
  echo "    ok: $STEP ($((SECONDS - STEP_T0))s)"
}

# First line of a command's output, without a pipe (pipefail would trip on head).
first_line() {
  local out
  out="$("$@" 2>&1 || true)"
  printf '%s' "${out%%$'\n'*}"
}
show() {
  local label="$1"; shift
  printf '  %-14s %s\n' "$label" "$(first_line "$@")"
}

echo "==> container"
echo "  image:         $PROVISO_IMAGE"
echo "  os:            $(. /etc/os-release && echo "$PRETTY_NAME")"
echo "  machine:       $(uname -m)"
echo "  kernel:        $(uname -r)"
echo "  user:          $(id -un) (uid $(id -u))"
echo "  home:          $HOME"
echo "  environment (everything the container received):"
env | sort | sed 's/^/    /'

case "$(uname -m)" in
  x86_64)  rust_triple="x86_64-unknown-linux-gnu";       node_arch="x64" ;;
  aarch64) rust_triple="aarch64-unknown-linux-gnu";      node_arch="arm64" ;;
  armv7l)  rust_triple="armv7-unknown-linux-gnueabihf";  node_arch="armv7l" ;;
  ppc64le) rust_triple="powerpc64le-unknown-linux-gnu";  node_arch="ppc64le" ;;
  s390x)   rust_triple="s390x-unknown-linux-gnu";        node_arch="s390x" ;;
  *) echo "No pinned rustup and Node download is known for machine type $(uname -m)." >&2; exit 1 ;;
esac

install_apt() {
  apt-get update
  apt-get install -y --no-install-recommends \
    ca-certificates curl git build-essential make python3
  apt-get clean
}

install_rustup() {
  local base="https://static.rust-lang.org/rustup/archive/${PROVISO_RUSTUP_VERSION}/${rust_triple}"
  local dir expected actual
  dir="$(mktemp -d)"
  curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/rustup-init" "$base/rustup-init"
  curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/rustup-init.sha256" "$base/rustup-init.sha256"
  expected="$(awk '{print $1}' "$dir/rustup-init.sha256")"
  actual="$(sha256sum "$dir/rustup-init" | awk '{print $1}')"
  if [[ "$expected" != "$actual" ]]; then
    echo "rustup-init checksum mismatch: expected $expected, got $actual" >&2
    return 1
  fi
  chmod +x "$dir/rustup-init"
  # No toolchain yet: rust-toolchain.toml in the repo must install it, as the README says.
  "$dir/rustup-init" -y --no-modify-path --profile minimal --default-toolchain none
  rm -rf "$dir"
  export PATH="$HOME/.cargo/bin:$PATH"
}

install_node() {
  local base="https://nodejs.org/dist/v${PROVISO_NODE_VERSION}"
  local file="node-v${PROVISO_NODE_VERSION}-linux-${node_arch}.tar.gz"
  local dir
  dir="$(mktemp -d)"
  curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/$file" "$base/$file"
  curl -fsSL --proto '=https' --tlsv1.2 -o "$dir/SHASUMS256.txt" "$base/SHASUMS256.txt"
  (cd "$dir" && grep " $file\$" SHASUMS256.txt | sha256sum -c -)
  tar -xzf "$dir/$file" -C /usr/local --strip-components=1
  rm -rf "$dir"
}

clone_repo() {
  local url="$1" dir="$2" ref="$3"
  git clone "$url" "$dir"
  git -C "$dir" checkout --detach "$ref"
  echo "    $dir at $(git -C "$dir" rev-parse HEAD) ($(git -C "$dir" log -1 --format=%s))"
}

install_pnpm() {
  local spec
  spec="$(node -p 'require("/work/Proviso-sdk/package.json").packageManager')"
  case "$spec" in
    pnpm@*) ;;
    *) echo "packageManager in Proviso-sdk/package.json is '$spec', not a pnpm pin" >&2; return 1 ;;
  esac
  echo "    packageManager: $spec"
  corepack enable
  corepack prepare "$spec" --activate
}

mkdir -p /work
step apt install_apt
step rustup install_rustup
step node install_node

echo
echo "==> tool versions (before setup; the Rust toolchain is installed by make setup)"
show "bash" bash --version
show "git" git --version
show "curl" curl --version
show "gcc" gcc --version
show "make" make --version
show "python3" python3 --version
show "rustup" rustup --version
show "node" node --version
show "corepack" corepack --version

step clone-contracts clone_repo "$PROVISO_CONTRACTS_URL" /work/Proviso-contracts "$PROVISO_REF_CONTRACTS"
cd /work/Proviso-contracts
step contracts-setup make setup
echo
echo "==> tool versions (Rust toolchain from rust-toolchain.toml)"
show "rustc" rustc --version
show "cargo" cargo --version
show "rustfmt" cargo fmt --version
show "clippy" cargo clippy --version
step contracts-check make check

step clone-sdk clone_repo "$PROVISO_SDK_URL" /work/Proviso-sdk "$PROVISO_REF_SDK"
cd /work/Proviso-sdk
step pnpm install_pnpm
show "pnpm" pnpm --version
step sdk-setup pnpm setup:dev
step sdk-check pnpm check

echo
echo "==> all steps passed"
INNER_EOF

started=$(date +%s)
echo "==> clean-clone-test"
echo "  date:            $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "  docker client:   $(docker version --format '{{.Client.Version}}' 2>/dev/null || echo unknown)"
echo "  docker server:   $docker_server"
echo "  image:           $IMAGE"
echo "  platform:        ${platform:-host default}"
echo "  contracts:       $CONTRACTS_URL @ $ref_contracts"
echo "  sdk:             $SDK_URL @ $ref_sdk"
echo "  break:           ${break_step:-none}"
echo "  host files:      none mounted"
echo "  host env:        none passed; only the PROVISO_* values above"

docker_args=(run --rm --init)
if [[ -n "$platform" ]]; then
  docker_args+=(--platform "$platform")
fi
docker_args+=(
  --env "PROVISO_IMAGE=$IMAGE"
  --env "PROVISO_RUSTUP_VERSION=$RUSTUP_VERSION"
  --env "PROVISO_NODE_VERSION=$NODE_VERSION"
  --env "PROVISO_CONTRACTS_URL=$CONTRACTS_URL"
  --env "PROVISO_SDK_URL=$SDK_URL"
  --env "PROVISO_REF_CONTRACTS=$ref_contracts"
  --env "PROVISO_REF_SDK=$ref_sdk"
  --env "PROVISO_BREAK=$break_step"
)

# MSYS_NO_PATHCONV stops Git Bash on Windows from rewriting arguments that
# look like POSIX paths. It is ignored everywhere else.
status=0
MSYS_NO_PATHCONV=1 docker "${docker_args[@]}" "$IMAGE" bash -c "$INNER" </dev/null || status=$?

elapsed=$(( $(date +%s) - started ))
printf '\n==> total time: %dm %02ds\n' $((elapsed / 60)) $((elapsed % 60))
if [[ $status -eq 0 ]]; then
  echo "==> result: PASS (both repos set up and checked from a clean clone)"
else
  echo "==> result: FAIL (exit $status). The failing step is named above." >&2
fi
exit "$status"
