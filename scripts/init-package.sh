#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo "usage: scripts/init-package.sh <package-name> [self-name]" >&2
    exit 1
fi

name="$1"
self="${2:-${name%-laravel}}"

if ! printf '%s' "$name" | grep -Eq '^[a-z][a-z0-9-]*$'; then
    echo "package name must be kebab-case (a-z, 0-9, -)" >&2
    exit 1
fi

if ! printf '%s' "$self" | grep -Eq '^[a-z][a-z0-9-]*$'; then
    echo "self name must be kebab-case (a-z, 0-9, -)" >&2
    exit 1
fi

if ! grep -q '^name = "everything-laravel"$' Cargo.toml; then
    echo "Cargo.toml is not the pristine everything-laravel template" >&2
    echo "copy the repository first, then run this script in the copy" >&2
    exit 1
fi

repo="${name}-rust"
snake="${name//-/_}"
self_env="${self//-/_}"
self_upper="$(printf '%s' "$self_env" | tr '[:lower:]' '[:upper:]')"
self_pascal="$(
    printf '%s' "$self" |
        awk -F- '{
            for (i = 1; i <= NF; i++) {
                printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2)
            }
            print ""
        }'
)"

# Find the files that mention the template. `find` prunes the build and VCS
# directories, and `-exec ... +` avoids relying on GNU-only grep options.
files="$(
    find . \
        \( -name target -o -name .git \) -prune -o \
        -type f ! -name init-package.sh ! -name .env \
        -exec grep -lI \
            -e 'everything-laravel' \
            -e 'everything_laravel' \
            -e 'EverythingServiceProvider' \
            -e 'EverythingConfig' \
            -e 'everything:greet' \
            -e 'EVERYTHING_' \
            -e 'Hello from everything' \
            -e 'everything playground' \
            -e 'everything::' \
            -e '"everything"' \
            -e '/everything' \
            -e 'everything.css' \
            -e '`everything`' \
            {} + 2>/dev/null || true
)"

while IFS= read -r file; do
    [ -n "$file" ] || continue

    # `-i.bak` is understood by both GNU sed and BSD/macOS sed; the backup is
    # removed after a successful edit.
    sed -i.bak \
        -e "s|everything-laravel-rust|$repo|g" \
        -e "s|everything-laravel|$name|g" \
        -e "s|everything_laravel|$snake|g" \
        -e "s|EverythingServiceProvider|${self_pascal}ServiceProvider|g" \
        -e "s|EverythingConfig|${self_pascal}Config|g" \
        -e "s|Everything|$self_pascal|g" \
        -e "s|everything:greet|$self:greet|g" \
        -e "s|EVERYTHING_|${self_upper}_|g" \
        -e "s|Hello from everything|Hello from $self|g" \
        -e "s|everything playground|$self playground|g" \
        -e "s|everything::|$self::|g" \
        -e "s|\"everything\"|\"$self\"|g" \
        -e "s|/everything|/$self|g" \
        -e "s|everything.css|$self.css|g" \
        -e "s|\`everything\`|\`$self\`|g" \
        "$file"
    rm -f "$file.bak"
done <<< "$files"

# The template's stylesheet is named after the self-reference, so rename the
# file as well as the references to it.
if [ -f public/everything.css ]; then
    mv public/everything.css "public/$self.css"
fi

echo "Initialized $name"
echo "Repository: $repo"
echo "Crate: $name"
echo "Self-reference: $self"
echo "Next: review Cargo.toml, src/, database/migrations/, and tests/, then run:"
echo "  cargo test -p $name --all-targets --features sqlite"
