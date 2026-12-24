#!/bin/sh
# Install a published Standpoint release and print its stdio configuration.
set -eu
umask 077

say() { printf '%s\n' "$*" >&2; }
fail() { say "standpoint quick: $*"; exit 1; }

tag=
uninstall=
usage() { fail "Usage: quick.sh [--uninstall] [--tag TAG]."; }
if [ "${1-}" = --uninstall ]; then uninstall=1; shift; fi
case $# in
    0) ;;
    2) [ "$1" = --tag ] && [ -n "$2" ] || usage; tag=$2 ;;
    *) usage ;;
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
lock_base() {
    [ "${locked-}" = yes ] && return 0
    base=$(CDPATH= cd -- "$base" && pwd -P)
    exec 9<"$base"
    flock -x 9
    locked=yes
}
viewer=
if [ -n "${DISPLAY-}${WAYLAND_DISPLAY-}" ]; then viewer=desktop; fi
entry() {
    jq -e --arg viewer "$viewer" '
        .mcpServers.standpoint |= (
            .env |= del(.DISPLAY, .XAUTHORITY, .WAYLAND_DISPLAY, .DBUS_SESSION_BUS_ADDRESS) |
            .args |= ((if .[-2] == "--viewer" then .[:-2] else . end) +
                (if $viewer == "" then [] else ["--viewer", $viewer] end))
        )' "$1"
}
already_installed() {
    config=$base/$tag/mcp.json
    [ -n "$tag" ] && [ ! -L "$base/$tag" ] && [ ! -L "$config" ] || return 1
    launcher=$(jq -er '.mcpServers.standpoint.command | strings' "$config" 2>/dev/null) || return 1
    active=$(readlink -f -- "$base/$tag/native/current/app/bin/standpoint") || return 1
    case $active in "$base/$tag/native/"*/app/bin/standpoint) ;; *) return 1 ;; esac
    [ "$(readlink -f -- "$launcher")" = "$active" ] && [ -x "$active" ] &&
        timeout 5 "$active" --help >/dev/null 2>&1 || return 1
    printed=$(entry "$config") || return 1
    if [ "$printed" != "$(jq -e . "$config")" ]; then
        updated=$(mktemp "$base/$tag/.mcp.XXXXXX") || fail "Could not update $config."
        if ! printf '%s\n' "$printed" > "$updated" || ! mv -fT -- "$updated" "$config"; then
            rm -f -- "$updated"
            fail "Could not update $config."
        fi
    fi
    printf '%s\n' "$printed"
    say "Standpoint $tag is already installed."
}
next_step() {
    say "Register the printed standpoint entry in your MCP client, then reload and check its status."
    [ -z "$viewer" ] || say "For headless use, change --viewer desktop to --viewer none."
}
if [ -d "$base" ]; then lock_base; fi
if [ -z "$uninstall" ] && already_installed; then next_step; exit 0; fi
if [ -n "$uninstall" ] && [ -z "$tag" ]; then
    for candidate in "$base"/*; do
        [ ! -L "$candidate" ] && [ -f "$candidate/mcp.json" ] || continue
        [ -z "$tag" ] || fail "More than one tag is installed. Specify --tag TAG."
        tag=${candidate##*/}
    done
    [ -n "$tag" ] || fail "No quick installation found."
    check_tag
fi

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
if [ -z "$uninstall" ] && [ -n "$missing" ]; then
    say "Needed on Ubuntu: sudo apt install$missing"
    features
    exit 1
fi

work=$(mktemp -d)
new_target=
previous=
trap 'rm -rf -- "$work"
    if [ -n "$new_target" ] && [ ! -d "$new_target/previous" ]; then rm -rf -- "$new_target"; fi
    if [ -n "$previous" ]; then
        if [ -d "$previous/tag" ]; then mv -- "$previous/tag" "$target"; fi
        rmdir -- "$previous"
    fi' 0
trap 'exit 1' HUP INT TERM
repo=oguirado/Standpoint
github=https://github.com/$repo
transfer() {
    request=$1 output=$2
    shift 2
    curl -q -fsSL --proto '=https' --connect-timeout 5 --max-time 120 \
        -w '%{http_code}' -o "$output" "$@" "$request"
}
fetch() {
    if code=$(transfer "$1" "$2" ${4:+--max-filesize "$4"} 2>/dev/null); then
        return 0
    else
        case $? in
            7|28) if code=$(transfer "$1" "$2" --ipv4 ${4:+--max-filesize "$4"} 2>/dev/null); then return 0; fi ;;
        esac
    fi
    if [ "$code" = 404 ]; then
        [ -z "${3-}" ] || fail "$3"
        return 1
    fi
    fail "Could not reach GitHub to fetch $2. Check your network connection."
}
progress() { say "downloading $1 of $2: $3"; }
cd "$work"
if [ -z "$tag" ]; then
    fetch "https://api.github.com/repos/$repo/releases/latest" latest.json "No published Standpoint release was found."
    tag=$(jq -er '.tag_name' latest.json 2>/dev/null) || fail "GitHub did not return a release tag."
    check_tag
    progress 1 1 latest.json
    if already_installed; then next_step; exit 0; fi
fi
url=$github/releases/download/$tag
sums=SHA256SUMS$suffix
manifest=runtime-manifest$suffix.json
installer=standpoint-install$suffix
target=$base/$tag
[ ! -L "$target" ] || fail "The install directory is a symbolic link."
pin() {
    awk -v asset="$1" '
        $2 == asset && NF == 2 { digest = $1; matches++ }
        END {
            if (matches != 1 || length(digest) != 64 || digest ~ /[^0-9a-f]/) exit 1
            print digest
        }' "$sums"
}
release_metadata() {
    fetch "$url/$sums" "$sums" "Release $tag has no checksum file for Linux $arch."
    fetch "$url/$manifest" "$manifest" "Release $tag has no runtime manifest for Linux $arch."
    manifest_pin=$(pin "$manifest") &&
        printf '%s  %s\n' "$manifest_pin" "$manifest" | sha256sum --check --strict --status ||
        fail "SHA256SUMS verification failed for $manifest."
    revision=$(jq -er --arg arch "$arch" 'select(.arch == $arch) | .revision | select(test("^[a-f0-9]{40}$"))' "$manifest" 2>/dev/null) ||
        fail "Invalid release manifest for Linux $arch."
    installer_pin=$(pin "$installer") || fail "Missing installer pin in $sums."
    helper_pin=$(pin "standpoint-viewer$suffix") || fail "Missing viewer pin in $sums."
    wheel=$(jq -er '.wheel.filename | select(test("^standpoint-[A-Za-z0-9_.-]+[.]whl$"))' "$manifest" 2>/dev/null) ||
        fail "Invalid wheel name in $manifest."
    wheel_pin=$(pin "$wheel") || fail "Missing wheel pin in $sums."
    jq -e --arg installer "$installer_pin" --arg helper "$helper_pin" --arg wheel "$wheel_pin" \
        '.installer.sha256 == $installer and .helper.sha256 == $helper and .wheel.row.sha256 == $wheel' \
        "$manifest" >/dev/null || fail "Artifact pins in $manifest disagree with $sums."
}
download_installer() {
    progress "$1" "$2" "$installer"
    fetch "$url/$installer" "$installer" "Release $tag has no native installer for Linux $arch."
    printf '%s  %s\n' "$installer_pin" "$installer" | sha256sum --check --strict --status ||
        fail "SHA256SUMS verification failed for $installer."
    chmod 700 "$installer"
}
if [ -n "$uninstall" ]; then
    if [ -e "$target" ] && [ ! -f "$target/mcp.json" ] && [ ! -d "$target/native" ]; then
        fail "No quick installation found at $target."
    fi
    if [ -d "$target/native" ]; then
        [ ! -L "$target/native" ] || fail "The native prefix is a symbolic link."
        native=$target/standpoint-install
        if [ -f "$target/installer.sha256" ] && [ -f "$native" ] && [ ! -L "$native" ]; then
            sum=$(sha256sum < "$native")
            [ "${sum%% *}" = "$(cat "$target/installer.sha256")" ] ||
                fail "SHA256SUMS verification failed for $installer."
        else
            release_metadata
            progress 1 3 "$sums"
            progress 2 3 "$manifest"
            download_installer 3 3
            native=$work/$installer
        fi
        "$native" uninstall --prefix "$target/native" >&2
        if [ -d "$target/native" ]; then
            rmdir -- "$target/native" 2>/dev/null || fail "Native uninstall left files in $target/native."
        fi
    fi
    rm -rf -- "$target"
    say "Removed Standpoint $tag. Packages installed with apt and other tags stay."
    say "Remove the standpoint entry from your MCP client and reload it."
    exit 0
fi
release_metadata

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
if [ -z "$python" ]; then
    if jq -e '.dependencies_by_python == null' "$manifest" >/dev/null; then
        fail "Release $tag requires CPython 3.12 (cp312) with venv support."
    fi
    fail "No installed CPython with venv support matches release $tag ($abi)."
fi

attestation_help=$(gh attestation verify --help 2>/dev/null || :)
bundle=attestation-x86_64.jsonl
total=4
if [ "$arch" = x86_64 ] && printf '%s\n' "$attestation_help" | grep -q -- --source-digest &&
    printf '%s\n' "$attestation_help" | grep -q -- --signer-workflow &&
    printf '%s\n' "$attestation_help" | grep -q -- --bundle; then total=5; fi
progress 1 "$total" "$sums"
progress 2 "$total" "$manifest"
if [ "$total" = 5 ]; then progress 3 "$total" "$bundle"; fi
if [ "$total" = 5 ] && fetch "$url/$bundle" "$bundle"; then
    env -i PATH="$PATH" HOME="$work" gh attestation verify "$sums" --bundle "$bundle" \
        --repo "$repo" --signer-workflow "$repo/.github/workflows/release-x86_64.yml" \
        --source-digest "$revision" >&2 || fail "Release attestation verification failed."
else
    say "Release attestation could not be checked. SHA256SUMS and the bootstrap artifact checks still apply."
fi

# Historical bootstraps need a wheelhouse when the manifest has only CPython 3.12 rows.
set --
if jq -e '.dependencies_by_python == null' "$manifest" >/dev/null; then
    mkdir wheelhouse
    jq -er '
        .dependencies[] |
        select(.filename | test("^[A-Za-z0-9][A-Za-z0-9_.-]*[.]whl$")) |
        select(.row.sha256 | test("^[a-f0-9]{64}$")) |
        select(.row.bytes > 0 and (.row.bytes | floor) == .row.bytes) |
        select(.row.mode >= 0 and .row.mode <= 511 and (.row.mode | floor) == .row.mode) |
        [.filename, .row.sha256, .row.bytes, .row.mode] | @tsv
    ' "$manifest" > dependency-pins &&
        [ "$(wc -l < dependency-pins)" -eq "$(jq '.dependencies | length' "$manifest")" ] ||
        fail "Invalid CPython 3.12 dependency pins in $manifest."
    while IFS="$(printf '\t')" read -r name digest bytes mode; do
        package=${name%%-*}
        first=${package%"${package#?}"}
        path=wheelhouse/$name
        [ "$((mode & 022))" -eq 0 ] || fail "Unsafe pinned dependency mode for $name."
        fetch "https://files.pythonhosted.org/packages/cp312/$first/$package/$name" "$path" \
            "Pinned dependency $name is unavailable." "$bytes"
        [ "$(wc -c < "$path")" -eq "$bytes" ] &&
            printf '%s  %s\n' "$digest" "$path" | sha256sum --check --strict --status ||
            fail "Dependency verification failed for $name."
        chmod "$(printf '%o' "$mode")" "$path"
    done < dependency-pins
    set -- --wheelhouse "$work/wheelhouse"
fi

# Use the release's bootstrap source for the pinned runtime.
progress "$((total - 1))" "$total" source.tar.gz
fetch "$github/archive/$revision.tar.gz" source.tar.gz "The release source archive is unavailable."
download_installer "$total" "$total"
root=Standpoint-$revision
tar -xzf source.tar.gz --strip-components=1 "$root/pyproject.toml" "$root/install/linux/install.sh" \
    "$root/install/linux/release.py" "$root/install/linux/wheel_backend.py" ||
    fail "Could not extract the release bootstrap."
if [ ! -d "$base" ]; then mkdir -p -- "$base"; fi
lock_base
if already_installed; then next_step; exit 0; fi
target=$base/$tag
[ ! -L "$target" ] || fail "The install directory is a symbolic link."
if [ -d "$target" ]; then
    previous=$(mktemp -d "$base/.quick-repair.XXXXXX")
    mv -- "$target" "$previous/tag"
fi
mkdir -- "$target" || fail "Could not create a new install directory at $target."
new_target=$target
mv -- "$installer" "$target/standpoint-install"
printf '%s\n' "$installer_pin" > "$target/installer.sha256"
unset PIP_FIND_LINKS
sh install/linux/install.sh bootstrap "$@" --release-tag "$tag" --revision "$revision" --prefix "$target/native" \
    --json --python "$python" --manifest-sha256 "$manifest_pin" --installer-sha256 "$installer_pin" \
    > "$work/bootstrap.json"
jq -e '{mcpServers: {standpoint: .client}} | select(.mcpServers.standpoint.command | type == "string")' \
    "$work/bootstrap.json" > "$work/mcp.json" && entry "$work/mcp.json" > "$target/mcp.json" ||
    fail "Bootstrap did not return an MCP entry."
if [ -n "$previous" ]; then
    mv -- "$previous/tag" "$target/previous"
fi
new_target=
cat "$target/mcp.json"
features
next_step
