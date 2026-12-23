#!/bin/sh
# Install a published Standpoint release and print its stdio configuration.
set -eu
umask 077

say() { printf '%s\n' "$*" >&2; }
fail() { say "standpoint quick: $*"; exit 1; }

tag=
case $# in
    0) ;;
    2) [ "$1" = --tag ] && [ -n "$2" ] || fail "Usage: quick.sh [--tag TAG]."; tag=$2 ;;
    *) fail "Usage: quick.sh [--tag TAG]." ;;
esac
check_tag() {
    case $tag in
        [!a-zA-Z0-9]*|*[!a-zA-Z0-9._-]*|'') fail "Invalid release tag." ;;
    esac
}
[ -z "$tag" ] || check_tag
system=$(uname -s)
arch=$(uname -m)
case $system:$arch in
    Linux:x86_64) suffix=-x86_64 ;;
    Linux:aarch64) suffix= ;;
    *) fail "No release files are available for $system $arch." ;;
esac

base=${XDG_DATA_HOME:-"$HOME/.local/share"}/standpoint
case $base in /*) ;; *) fail "XDG_DATA_HOME must be an absolute path." ;; esac
already_installed() {
    [ -n "$tag" ] && [ ! -L "$base/$tag" ] && [ ! -L "$base/$tag/mcp.json" ] &&
        [ -s "$base/$tag/mcp.json" ] || return 1
    say "Standpoint $tag is already installed."
    cat "$base/$tag/mcp.json"
}
next_step() { say "Register the printed standpoint entry in your MCP client, then reload and check its status."; }
if already_installed; then next_step; exit 0; fi

missing=
for binding in curl:curl jq:jq Xvfb:xvfb xauth:xauth dbus-daemon:dbus-daemon \
    dbus-run-session:dbus-bin gdbus:libglib2.0-bin gedit:gedit; do
    command -v "${binding%:*}" >/dev/null 2>&1 || missing="$missing ${binding#*:}"
done
[ -s /etc/ssl/certs/ca-certificates.crt ] || missing="$missing ca-certificates"
[ -x /usr/bin/python3 ] || missing="$missing python3"
if ! /usr/bin/python3 -IBS -c 'import ensurepip; ensurepip.version()' 2>/dev/null; then
    missing="$missing python3-venv"
fi
[ -x /usr/libexec/at-spi-bus-launcher ] || command -v at-spi-bus-launcher >/dev/null ||
    missing="$missing at-spi2-core"
features() {
    if ! command -v tesseract >/dev/null || ! tesseract --list-langs 2>/dev/null | grep -qx eng; then
        say "For text in pictures: sudo apt install tesseract-ocr tesseract-ocr-eng"
    fi
    if ! command -v google-chrome >/dev/null && ! command -v google-chrome-stable >/dev/null; then
        say "For web pages: install packaged Google Chrome (google-chrome-stable where available)."
    fi
}
if [ -n "$missing" ]; then
    say "Needed on Ubuntu: sudo apt install$missing"
    features
    exit 1
fi

work=$(mktemp -d)
new_target=
trap 'rm -rf -- "$work"; if [ -n "$new_target" ]; then rm -rf -- "$new_target"; fi' 0
trap 'exit 1' HUP INT TERM
repo=oguirado/Standpoint
github=https://github.com/$repo
fetch() {
    if code=$(curl -q -fsSL --proto '=https' --connect-timeout 10 --max-time 120 \
        -w '%{http_code}' -o "$2" "$1" 2>/dev/null); then
        return 0
    fi
    if [ "$code" = 404 ]; then
        [ -z "${3-}" ] || fail "$3"
        return 1
    fi
    fail "Could not reach GitHub to fetch $2. Check your network connection."
}
cd "$work"
if [ -z "$tag" ]; then
    fetch "https://api.github.com/repos/$repo/releases/latest" latest.json "No published Standpoint release was found."
    tag=$(jq -er '.tag_name' latest.json 2>/dev/null) || fail "GitHub did not return a release tag."
    check_tag
    if already_installed; then next_step; exit 0; fi
fi
url=$github/releases/download/$tag
sums=SHA256SUMS$suffix
manifest=runtime-manifest$suffix.json
fetch "$url/$sums" "$sums" "Release $tag has no checksum file for Linux $arch."
fetch "$url/$manifest" "$manifest" "Release $tag has no runtime manifest for Linux $arch."
pin() {
    awk -v asset="$1" '
        $2 == asset && NF == 2 { digest = $1; matches++ }
        END {
            if (matches != 1 || length(digest) != 64 || digest ~ /[^0-9a-f]/) exit 1
            print digest
        }' "$sums"
}
manifest_pin=$(pin "$manifest") &&
    printf '%s  %s\n' "$manifest_pin" "$manifest" | sha256sum --check --strict --status ||
    fail "SHA256SUMS verification failed for $manifest."
revision=$(jq -er --arg arch "$arch" 'select(.arch == $arch) | .revision | select(test("^[a-f0-9]{40}$"))' "$manifest" 2>/dev/null) ||
    fail "Invalid release manifest for Linux $arch."
installer_pin=$(pin "standpoint-install$suffix") || fail "Missing installer pin in $sums."
helper_pin=$(pin "standpoint-viewer$suffix") || fail "Missing viewer pin in $sums."
wheel=$(jq -er '.wheel.filename | select(test("^standpoint-[A-Za-z0-9_.-]+[.]whl$"))' "$manifest" 2>/dev/null) ||
    fail "Invalid wheel name in $manifest."
wheel_pin=$(pin "$wheel") || fail "Missing wheel pin in $sums."
jq -e --arg installer "$installer_pin" --arg helper "$helper_pin" --arg wheel "$wheel_pin" \
    '.installer.sha256 == $installer and .helper.sha256 == $helper and .wheel.row.sha256 == $wheel' \
    "$manifest" >/dev/null || fail "Artifact pins in $manifest disagree with $sums."

abi=$(jq -er '.abi.tag | select(test("^cp3[0-9]+-(abi3|cp3[0-9]+[a-z]*)-linux_[a-z0-9_]+$"))' "$manifest" 2>/dev/null) ||
    fail "Invalid CPython ABI in $manifest."
min=${abi#cp3}; min=${min%%-*}
tags=$(jq -r '(.dependencies_by_python // {}) | keys[] | select(test("^cp3[0-9]+$"))' "$manifest")
python=
# Try the distro Python first, then PATH interpreters for the pinned wheel sets.
for name in /usr/bin/python3 python3 "python3.$min" $(printf '%s\n' "$tags" | sed -n 's/^cp3/python3./p'); do
    candidate=$(command -v "$name") || continue
    observed=$("$candidate" -IBS -c '
import ensurepip, sys, sysconfig
assert sys.implementation.name == "cpython" and sys.version_info.major == 3
ensurepip.version()
platform = sysconfig.get_platform().replace("-", "_").replace(".", "_")
print(f"{sys.version_info.minor}:{sys.abiflags}:{platform}")
' 2>/dev/null) || continue
    minor=${observed%%:*}; rest=${observed#*:}; flags=${rest%%:*}; platform=${rest#*:}
    case "$abi" in
        cp3"$minor"-cp3"$minor$flags"-"$platform") python=$candidate; break ;;
        *-abi3-"$platform")
            [ -z "$flags" ] && [ "$minor" -ge "$min" ] || continue
            if [ "$minor" = 12 ] || printf '%s\n' "$tags" | grep -qx "cp3$minor"; then
                python=$candidate; break
            fi ;;
    esac
done
[ -n "$python" ] || fail "No installed CPython with venv support matches release $tag ($abi)."

attestation_help=$(gh attestation verify --help 2>/dev/null || :)
bundle=attestation-x86_64.jsonl
if [ "$arch" = x86_64 ] && printf '%s\n' "$attestation_help" | grep -q -- --source-digest &&
    printf '%s\n' "$attestation_help" | grep -q -- --signer-workflow &&
    printf '%s\n' "$attestation_help" | grep -q -- --bundle &&
    fetch "$url/$bundle" "$bundle"; then
    env -i PATH="$PATH" HOME="$work" gh attestation verify "$sums" --bundle "$bundle" \
        --repo "$repo" --signer-workflow "$repo/.github/workflows/release-x86_64.yml" \
        --source-digest "$revision" >&2 || fail "Release attestation verification failed."
else
    say "Release attestation could not be checked. SHA256SUMS and the bootstrap artifact checks still apply."
fi

# Use the release's bootstrap source and let it fetch the pinned runtime and wheels.
fetch "$github/archive/$revision.tar.gz" source.tar.gz "The release source archive is unavailable."
root=Standpoint-$revision
tar -xzf source.tar.gz --strip-components=1 "$root/pyproject.toml" "$root/install/linux/install.sh" \
    "$root/install/linux/release.py" "$root/install/linux/wheel_backend.py" ||
    fail "Could not extract the release bootstrap."
mkdir -p -- "$base"
base=$(CDPATH= cd -- "$base" && pwd -P)
exec 9<"$base"
flock -x 9
if already_installed; then next_step; exit 0; fi
target=$base/$tag
mkdir -- "$target" || fail "Could not create a new install directory at $target."
new_target=$target
unset PIP_FIND_LINKS
sh install/linux/install.sh bootstrap --release-tag "$tag" --revision "$revision" --prefix "$target/native" \
    --json --python "$python" --manifest-sha256 "$manifest_pin" --installer-sha256 "$installer_pin" \
    > "$work/bootstrap.json"
jq -e '{mcpServers: {standpoint: .client}} | select(.mcpServers.standpoint.command | type == "string")' \
    "$work/bootstrap.json" > "$target/.mcp.json" || fail "Bootstrap did not return an MCP entry."
mv -- "$target/.mcp.json" "$target/mcp.json"
new_target=
cat "$target/mcp.json"
features
next_step
