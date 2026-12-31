#!/usr/bin/env bash
# Checks that the clippy.toml files of tenure-core, tenure-sim, tenure-buildings, tenure-town and
# tenure-prepare are in force. For each file it runs clippy on lint-fixtures/disallowed, which uses
# every disallowed path once, with that file as clippy's configuration, and requires clippy to fail and
# to report every path the file lists. A missing file, a renamed key or a path that no longer resolves
# therefore fails the check, as does a clippy failure for any other reason.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$root/lint-fixtures/disallowed/Cargo.toml"
status=0

for crate in tenure-core tenure-sim tenure-buildings tenure-town tenure-prepare; do
    conf_dir="$root/crates/$crate"
    conf="$conf_dir/clippy.toml"
    if [[ ! -f "$conf" ]]; then
        echo "error: $conf does not exist" >&2
        status=1
        continue
    fi

    mapfile -t paths < <(sed -n 's/^ *{ *path *= *"\([^"]*\)".*/\1/p' "$conf")
    if [[ ${#paths[@]} -eq 0 ]]; then
        echo "error: found no disallowed paths in $conf" >&2
        status=1
        continue
    fi

    if output="$(CLIPPY_CONF_DIR="$conf_dir" cargo clippy --manifest-path "$fixture" --color never \
        -- -D warnings 2>&1)"; then
        echo "error: clippy passed the fixture with $conf" >&2
        status=1
        continue
    fi

    missing=()
    for path in "${paths[@]}"; do
        if ! grep -qF -e "use of a disallowed method \`$path\`" -e "use of a disallowed type \`$path\`" \
            <<<"$output"; then
            missing+=("$path")
        fi
    done

    if [[ ${#missing[@]} -gt 0 ]]; then
        echo "$output" >&2
        echo "error: clippy did not report these paths from $conf:" >&2
        printf '  %s\n' "${missing[@]}" >&2
        status=1
    else
        echo "$crate: clippy reported all ${#paths[@]} disallowed paths"
    fi
done

exit "$status"
