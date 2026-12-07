#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TEMP_HEADER="$(mktemp)"
trap 'rm -f "$TEMP_HEADER"' EXIT
cd "$ROOT"

cbindgen --config bindings/cbindgen.toml --crate core-ffi --output "$TEMP_HEADER" crates/core-ffi
grep -q 'bxg_client_create_json' "$TEMP_HEADER"
grep -q 'bxg_client_create_json' bindings/include/beixiaoguo_core.h
grep -q 'bxg_client_call_json' "$TEMP_HEADER"
grep -q 'bxg_client_call_json' bindings/include/beixiaoguo_core.h
grep -q 'bxg_client_close' "$TEMP_HEADER"
grep -q 'bxg_client_close' bindings/include/beixiaoguo_core.h
grep -q 'bxg_free_string' "$TEMP_HEADER"
grep -q 'bxg_free_string' bindings/include/beixiaoguo_core.h
grep -Eq 'char[[:space:]]*\*bxg_client_create_json' "$TEMP_HEADER"
grep -Eq 'char[[:space:]]*\*bxg_client_call_json' "$TEMP_HEADER"
grep -Eq 'char[[:space:]]*\*bxg_client_close' "$TEMP_HEADER"
grep -Eq 'void[[:space:]]+bxg_free_string' "$TEMP_HEADER"

grep -q 'bxg_client_create_json_with_host' "$TEMP_HEADER"
grep -q 'bxg_client_create_json_with_host' bindings/include/beixiaoguo_core.h
grep -q 'BxgHostCallbacks' "$TEMP_HEADER"
grep -q 'BxgHostCallbacks' bindings/include/beixiaoguo_core.h
grep -q 'registration_encode' "$TEMP_HEADER"
grep -q 'registration_encode' bindings/include/beixiaoguo_core.h
