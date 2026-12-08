#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TEMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TEMP_DIR"' EXIT
OUT_DIR="$TEMP_DIR/release-output"

bash "$ROOT/bindings/scripts/package-headers-docs.sh" "candidate-test" "$OUT_DIR"

cmp "$ROOT/bindings/include/beixiaoguo_core.h" "$OUT_DIR/beixiaoguo_core.h"
test -s "$OUT_DIR/headers/module.modulemap"
test -s "$OUT_DIR/beixiaoguo-core-sdk-docs.zip"
test -s "$OUT_DIR/beixiaoguo-core-sbom.spdx.json"
test -s "$OUT_DIR/cargo-license-inventory.tsv"
test -s "$OUT_DIR/THIRD_PARTY_LICENSES_AND_NOTICES.md"
test -s "$OUT_DIR/THIRD_PARTY_LICENSES_AND_NOTICES.zip"
test -s "$OUT_DIR/release-package-metadata.json"

python3 - "$OUT_DIR" <<'PY'
import csv
import json
import sys
from pathlib import Path
from zipfile import ZipFile

root = Path(sys.argv[1])
sbom = json.loads((root / "beixiaoguo-core-sbom.spdx.json").read_text(encoding="utf-8"))
assert sbom.get("spdxVersion") == "SPDX-2.3"
assert sbom.get("SPDXID") == "SPDXRef-DOCUMENT"
assert sbom.get("packages"), "SPDX SBOM has no packages"
ids = [package["SPDXID"] for package in sbom["packages"]]
assert len(ids) == len(set(ids)), "SPDX package IDs are not unique"
assert all(package.get("licenseDeclared") for package in sbom["packages"])
with (root / "cargo-license-inventory.tsv").open(newline="", encoding="utf-8") as handle:
    rows = list(csv.DictReader(handle, delimiter="\t"))
assert rows, "resolved Cargo license inventory is empty"
assert all({"name", "version", "license_declared", "source", "cargo_lock_sha256", "license_files"} <= set(row) for row in rows)
for filename, required in (
    ("beixiaoguo-core-sdk-docs.zip", ("docs/SDK.md", "headers/beixiaoguo_core.h", "docs/ios/README.md", "docs/android/README.md")),
    ("THIRD_PARTY_LICENSES_AND_NOTICES.zip", ("THIRD_PARTY_LICENSES_AND_NOTICES.md", "cargo-license-inventory.tsv", "licenses/PROJECT-LICENSE-MIT.txt")),
):
    with ZipFile(root / filename) as archive:
        names = set(archive.namelist())
        assert all(name in names for name in required), f"required contents missing from {filename}"
        assert all(info.date_time == (1980, 1, 1, 0, 0, 0) for info in archive.infolist()), "ZIP entry timestamps must be normalized"
metadata = json.loads((root / "release-package-metadata.json").read_text(encoding="utf-8"))
assert metadata["source_rights_status"] == "OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION"
assert metadata["spdx_sbom"] == "beixiaoguo-core-sbom.spdx.json"
PY

if bash "$ROOT/bindings/scripts/package-headers-docs.sh" "../invalid" "$TEMP_DIR/invalid" >/dev/null 2>&1; then
  echo "Unsafe package version was accepted." >&2
  exit 1
fi

echo "Release package generator tests passed."
