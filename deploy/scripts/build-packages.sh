#!/usr/bin/env bash
set -euo pipefail

FORMATS="deb,rpm,archlinux"
SKIP_BUILD=false
RELEASE="${RELEASE:-1}"
OUT_DIR="dist"

usage() {
  cat <<'EOF'
Usage: build-packages.sh [OPTIONS]

Build native Linux package (linome) containing both CLI and GUI using nfpm.

Options:
      --formats <csv>  Comma-separated target formats: deb,rpm,archlinux (default: deb,rpm,archlinux).
      --skip-build     Skip cargo build --release and reuse existing binaries.
      --release <num>  Package release/revision number (default: 1, or $RELEASE).
      --output <dir>   Output directory for generated packages (default: dist).
  -h, --help           Show this help message and exit.

Environment overrides:
  ARCH        Target architecture (default: auto-detected amd64/arm64).
  MAINTAINER  Package maintainer (default: yrev <ferrya1997@gmail.com>).
  RELEASE     Package release/revision number (default: 1).
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --formats)
      if [ "$#" -lt 2 ]; then
        echo "Error: --formats requires a value." >&2
        exit 1
      fi
      FORMATS="$2"
      shift
      ;;
    --skip-build)
      SKIP_BUILD=true
      ;;
    --release)
      if [ "$#" -lt 2 ]; then
        echo "Error: --release requires a value." >&2
        exit 1
      fi
      RELEASE="$2"
      shift
      ;;
    --output)
      if [ "$#" -lt 2 ]; then
        echo "Error: --output requires a value." >&2
        exit 1
      fi
      OUT_DIR="$2"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
  shift
done

if ! command -v nfpm >/dev/null 2>&1; then
  cat >&2 <<'EOF'
Error: nfpm is not installed or not in PATH.

Install nfpm first:
  - Follow the official GPG-verified installation guide:
      https://nfpm.goreleaser.com/install/
  - Or download the latest release and verify checksums.txt from:
      https://github.com/goreleaser/nfpm/releases
EOF
  exit 1
fi

IFS=',' read -r -a FORMAT_LIST <<< "${FORMATS}"
if [ "${#FORMAT_LIST[@]}" -eq 0 ]; then
  echo "Error: --formats must include at least one format." >&2
  exit 1
fi

for fmt in "${FORMAT_LIST[@]}"; do
  case "${fmt}" in
    deb|rpm|archlinux) ;;
    *)
      echo "Error: unsupported format '${fmt}'. Supported: deb, rpm, archlinux." >&2
      exit 1
      ;;
  esac
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CARGO_MANIFEST="${REPO_ROOT}/src/apps/Cargo.toml"

VERSION="$(awk '
  /^\[workspace\.package\]/ { in_pkg=1; next }
  /^\[/ { in_pkg=0 }
  in_pkg && /^version[[:space:]]*=/ {
    gsub(/.*=[[:space:]]*"/, "")
    gsub(/".*/, "")
    print
    exit
  }
' "${CARGO_MANIFEST}")"

if [ -z "${VERSION}" ]; then
  echo "Error: could not read workspace version from ${CARGO_MANIFEST}." >&2
  exit 1
fi

if [ -z "${ARCH:-}" ]; then
  machine="$(uname -m)"
  case "${machine}" in
    x86_64) ARCH="amd64" ;;
    aarch64|arm64) ARCH="arm64" ;;
    *)
      echo "Error: unsupported architecture '${machine}'. Set ARCH explicitly (e.g., amd64 or arm64)." >&2
      exit 1
      ;;
  esac
fi

case "${ARCH}" in
  amd64) RPM_ARCH="x86_64" ;;
  arm64) RPM_ARCH="aarch64" ;;
  *) RPM_ARCH="${ARCH}" ;;
esac

MAINTAINER="${MAINTAINER:-yrev <ferrya1997@gmail.com>}"
export VERSION RELEASE ARCH MAINTAINER

if [ "${SKIP_BUILD}" = false ]; then
  echo "Building release binaries (version ${VERSION}, arch ${ARCH})..."
  cargo build --manifest-path "${CARGO_MANIFEST}" --release -p linome-cli -p linome-gui
fi

CLI_BIN="${REPO_ROOT}/src/apps/target/release/linome"
GUI_BIN="${REPO_ROOT}/src/apps/target/release/linome-gui"

if [ ! -f "${CLI_BIN}" ]; then
  echo "Error: missing binary ${CLI_BIN}. Run without --skip-build first." >&2
  exit 1
fi
if [ ! -f "${GUI_BIN}" ]; then
  echo "Error: missing binary ${GUI_BIN}. Run without --skip-build first." >&2
  exit 1
fi

mkdir -p "${REPO_ROOT}/${OUT_DIR}"
rm -f \
  "${REPO_ROOT}/${OUT_DIR}"/linome*.deb \
  "${REPO_ROOT}/${OUT_DIR}"/linome*.rpm \
  "${REPO_ROOT}/${OUT_DIR}"/linome*.pkg.tar.zst

cd "${REPO_ROOT}"
for fmt in "${FORMAT_LIST[@]}"; do
  echo "Packaging linome (${fmt})..."
  nfpm package \
    --config "${REPO_ROOT}/packaging/nfpm.yaml" \
    --packager "${fmt}" \
    --target "${OUT_DIR}"

  if [ "${fmt}" = "rpm" ]; then
    echo "Packaging linome (rpm-opensuse)..."
    nfpm package \
      --config "${REPO_ROOT}/packaging/nfpm-opensuse.yaml" \
      --packager rpm \
      --target "${OUT_DIR}/linome-${VERSION}-${RELEASE}.opensuse.${RPM_ARCH}.rpm"
  fi
done

echo "Generated packages in ${OUT_DIR}/:"
ls -lh "${OUT_DIR}"

if [[ ",${FORMATS}," == *",deb,"* ]]; then
  echo "Local install example: sudo apt install ./${OUT_DIR}/linome_${VERSION}-${RELEASE}_${ARCH}.deb"
fi
