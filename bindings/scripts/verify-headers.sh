#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TEMP_HEADER="$(mktemp)"
FIXED_HEADER="$(mktemp)"
GENERATED_NORMALIZED="$(mktemp)"
CHECKED_NORMALIZED="$(mktemp)"
MUTATED_NORMALIZED="$(mktemp)"
LAYOUT_CHECK="$(mktemp).c"
trap 'rm -f "$TEMP_HEADER" "$FIXED_HEADER" "$GENERATED_NORMALIZED" "$CHECKED_NORMALIZED" "$MUTATED_NORMALIZED" "$LAYOUT_CHECK"' EXIT
cd "$ROOT"

cbindgen --config bindings/cbindgen.toml --crate core-ffi --output "$TEMP_HEADER"

# cbindgen 0.28 renders Option<extern "C" fn> as opaque Option_* records.
# Rust's nullable function-pointer Option has the C function-pointer representation.
# Rewrite only those two known wrappers; fail closed if cbindgen output changes.
perl -0777 -e '
  my $text = do { local $/; <> };
  $text =~ s/typedef\s+struct\s+Option_BxgHostJsonCallback\s+Option_BxgHostJsonCallback\s*;\s*//s
    or die "cbindgen Option_BxgHostJsonCallback marker missing\\n";
  $text =~ s/typedef\s+struct\s+Option_BxgHostVoidCallback\s+Option_BxgHostVoidCallback\s*;\s*//s
    or die "cbindgen Option_BxgHostVoidCallback marker missing\\n";
  $text =~ s/Option_BxgHostJsonCallback/BxgHostJsonCallback/g;
  $text =~ s/Option_BxgHostVoidCallback/BxgHostVoidCallback/g;
  my $json = "";
  my $void = "";
  $text =~ s/(typedef\s+int32_t\s*\(\s*\*\s*BxgHostJsonCallback\s*\)\s*\([^;]*;\s*)//s
    and $json = $1 or die "cbindgen JSON callback typedef missing\\n";
  $text =~ s/(typedef\s+void\s*\(\s*\*\s*BxgHostVoidCallback\s*\)\s*\([^;]*;\s*)//s
    and $void = $1 or die "cbindgen void callback typedef missing\\n";
  $text =~ s/(typedef\s+struct\s*\{)/$json$void$1/s
    or die "cbindgen callback table declaration missing\\n";
  print $text;
' "$TEMP_HEADER" > "$FIXED_HEADER"

# Compare every declaration and field, not a hand-picked list of symbols.
# Comments and formatting whitespace are non-ABI metadata; declaration token
# order, types, constants, and callback struct layout remain checked.
normalize_header() {
    perl -0777 -pe 's{/\*.*?\*/}{}gs; s{//[^\n]*}{}g; s/\s+//g' "$1" > "$2"
}
normalize_header "$FIXED_HEADER" "$GENERATED_NORMALIZED"
normalize_header bindings/include/beixiaoguo_core.h "$CHECKED_NORMALIZED"
if ! cmp -s "$GENERATED_NORMALIZED" "$CHECKED_NORMALIZED"; then
    echo "Generated C header differs from the checked-in ABI header." >&2
    diff -u "$CHECKED_NORMALIZED" "$GENERATED_NORMALIZED" || true
    exit 1
fi

# Prove this comparator detects a changed ABI declaration.
sed 's/bxg_client_call_json/bxg_client_call_json__drift_probe/' \
    "$GENERATED_NORMALIZED" > "$MUTATED_NORMALIZED"
if cmp -s "$CHECKED_NORMALIZED" "$MUTATED_NORMALIZED"; then
    echo "Header drift comparator self-test failed." >&2
    exit 1
fi

cat > "$LAYOUT_CHECK" <<'EOF'
#include <stddef.h>
#include <stdint.h>
#include "beixiaoguo_core.h"

_Static_assert(BXG_HOST_CALLBACKS_ABI_VERSION == 1, "host ABI version drift");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->abi_version, uint32_t: 1, default: 0),
               "abi_version must remain uint32_t");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->struct_size, size_t: 1, default: 0),
               "struct_size must remain size_t");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->context, void *: 1, default: 0),
               "context must remain void pointer");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->exchange, BxgHostJsonCallback: 1, default: 0),
               "exchange callback type drift");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->sign, BxgHostJsonCallback: 1, default: 0),
               "sign callback type drift");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->registration_encode, BxgHostJsonCallback: 1, default: 0),
               "registration callback type drift");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->cancel_all, BxgHostVoidCallback: 1, default: 0),
               "cancel callback type drift");
_Static_assert(_Generic(((BxgHostCallbacks *)0)->close, BxgHostVoidCallback: 1, default: 0),
               "close callback type drift");
_Static_assert(offsetof(BxgHostCallbacks, abi_version) == 0,
               "abi_version offset drift");
_Static_assert(offsetof(BxgHostCallbacks, struct_size) ==
                   ((sizeof(uint32_t) + _Alignof(size_t) - 1) / _Alignof(size_t)) * _Alignof(size_t),
               "struct_size offset drift");
_Static_assert(offsetof(BxgHostCallbacks, context) ==
                   offsetof(BxgHostCallbacks, struct_size) + sizeof(size_t),
               "context offset drift");
_Static_assert(offsetof(BxgHostCallbacks, exchange) ==
                   offsetof(BxgHostCallbacks, context) + sizeof(void *),
               "exchange offset drift");
_Static_assert(offsetof(BxgHostCallbacks, sign) ==
                   offsetof(BxgHostCallbacks, exchange) + sizeof(BxgHostJsonCallback),
               "sign offset drift");
_Static_assert(offsetof(BxgHostCallbacks, registration_encode) ==
                   offsetof(BxgHostCallbacks, sign) + sizeof(BxgHostJsonCallback),
               "registration callback offset drift");
_Static_assert(offsetof(BxgHostCallbacks, cancel_all) ==
                   offsetof(BxgHostCallbacks, registration_encode) + sizeof(BxgHostJsonCallback),
               "cancel callback offset drift");
_Static_assert(offsetof(BxgHostCallbacks, close) ==
                   offsetof(BxgHostCallbacks, cancel_all) + sizeof(BxgHostVoidCallback),
               "close callback offset drift");
_Static_assert(sizeof(BxgHostCallbacks) ==
                   offsetof(BxgHostCallbacks, close) + sizeof(BxgHostVoidCallback),
               "BxgHostCallbacks size drift");
EOF

cc -std=c11 -Werror -fsyntax-only -I bindings/include "$LAYOUT_CHECK"
echo "Generated header, full ABI declarations, and BxgHostCallbacks layout verified."
