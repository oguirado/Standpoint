#!/bin/sh
# Install a published Standpoint release and print its stdio configuration.
set -eu
umask 077

say() { printf '%s\n' "$*" >&2; }
fail() { say "standpoint quick: $*"; exit 1; }

tag=
uninstall=
no_skill=
delete_profiles=
usage() { fail "Usage: quick.sh [--uninstall [--delete-profiles]] [--tag TAG] [--no-skill]."; }
while [ "$#" -gt 0 ]; do
    case $1 in
        --uninstall) uninstall=1 ;;
        --delete-profiles) delete_profiles=1 ;;
        --no-skill) no_skill=1 ;;
        --tag) [ -n "${2-}" ] && [ -z "$tag" ] || usage; tag=$2; shift ;;
        *) usage ;;
    esac
    shift
done
[ -z "$delete_profiles" ] || [ -n "$uninstall" ] || usage
check_tag() {
    case $tag in
        home|[!a-zA-Z0-9]*|*[!a-zA-Z0-9._-]*|'') fail "Invalid release tag." ;;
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
shared_config() {
    [ ! -L "$base/home" ] && [ ! -L "$shared" ] &&
        mkdir -p -- "$shared" && chmod 700 -- "$base/home" "$shared" ||
        fail "Could not prepare the private configuration directory at $shared."
}
entry() {
    jq -e --arg viewer "$viewer" --arg config "${2-}" '
        .mcpServers.standpoint |= (
            .env |= del(.DISPLAY, .XAUTHORITY, .WAYLAND_DISPLAY, .DBUS_SESSION_BUS_ADDRESS, .STANDPOINT_DISPLAY_RANGE) |
            (if $config == "" then . else .env.XDG_CONFIG_HOME = $config end) |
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
sync_install_files() {
    /usr/bin/python3 -IBS - "$HOME" "$base/$tag" "$uninstall" "$no_skill" <<'PY' >&2
from hashlib import sha256
from io import BytesIO
import json
import os
from pathlib import Path
import re
from shlex import quote
from tempfile import NamedTemporaryFile
from zipfile import ZipFile, ZipInfo
import sys

home, target = map(Path, sys.argv[1:3])
removing = bool(sys.argv[3])
marker = b"# standpoint-quick: sha256="
created = "user.standpoint-quick"

def seal(lines):
    return marker + sha256(b"".join(lines)).hexdigest().encode() + b"\n"

def publish(path, write, *, replace, mode=0o600):
    with NamedTemporaryFile(dir=path.parent, delete=False) as stream:
        temporary = Path(stream.name)
        try:
            write(stream)
            os.fchmod(stream.fileno(), mode)
            stream.close()
            if replace:
                temporary.replace(path)
            else:
                path.hardlink_to(temporary)
        finally:
            temporary.unlink(missing_ok=True)

def packaged_page(tag):
    app = tag / "native/current/app"
    source = next((path for lib in ("lib", "lib64") for path in
                   sorted((app / lib).glob("python*/site-packages/skills/standpoint/SKILL.md"))
                   if path.is_file() and not path.is_symlink()), None)
    return source.read_bytes() if source else None

def owned_zip(data):
    body, mark, digest = data.rpartition(marker)
    return (mark and int.from_bytes(body[-2:], "little") == len(mark + digest)
            and seal((body[:-2] + b"\0\0",)) == mark + digest)

def make_directory(path):
    if not path.exists():
        path.mkdir(mode=0o700)
        try:
            os.setxattr(path, created, b"1")
        except OSError:
            pass

def remove_directory(path):
    try:
        if os.getxattr(path, created) == b"1" and not any(path.iterdir()):
            path.rmdir()
    except OSError:
        pass

def launcher_entry(tag):
    cache = tag / "mcp.json"
    if tag.name == "home" or tag.is_symlink() or cache.is_symlink() or not cache.is_file():
        return None
    try:
        entry = json.loads(cache.read_bytes())["mcpServers"]["standpoint"]
        command = Path(entry["command"])
        active = (tag / "native/current/app/bin/standpoint").resolve(strict=True)
        if (command.is_absolute() and command.resolve(strict=True) == active
                and active.is_relative_to(tag / "native") and active.is_file() and os.access(active, os.X_OK)):
            return entry
    except (OSError, ValueError, KeyError, TypeError, RuntimeError):
        return None

def release_order(tag):
    match = re.fullmatch(r"v?(\d+(?:\.\d+)*)(?:-(.+))?", tag.name)
    if match is None:
        return (), False, (), (tag / "mcp.json").stat().st_mtime_ns
    version, pre = match.groups()
    identifiers = tuple((False, int(part)) if part.isdecimal() else (True, part)
                        for part in pre.split(".")) if pre else ()
    return tuple(map(int, version.split("."))), pre is None, identifiers, 0

def sync_launcher():
    path = home / ".local/bin/standpoint"
    present = path.exists()
    if any(part.is_symlink() for part in (path, path.parent, path.parent.parent)):
        print(f"Kept {path} (foreign or edited).")
        return
    lines = path.read_bytes().splitlines(keepends=True) if path.is_file() else []
    if present and (len(lines) < 3 or lines[1] != seal(lines[:1] + lines[2:])):
        print(f"Kept {path} (foreign or edited).")
        return
    selected = target
    if removing:
        if not present or lines[2] != f"# {json.dumps(str(target))}\n".encode():
            return
        candidates = [(tag, entry) for tag in target.parent.iterdir() if (entry := launcher_entry(tag))]
        if not candidates:
            path.unlink()
            remove_directory(path.parent)
            remove_directory(path.parent.parent)
            return
        selected, entry = max(candidates, key=lambda candidate: release_order(candidate[0]))
    else:
        entry = launcher_entry(target)
        if entry is None:
            raise ValueError(f"No installed launcher at {target}.")

    script = [f"# {json.dumps(str(selected))}", f"command={quote(entry['command'])}",
              'if [ -n "${DISPLAY-}" ] && [ -z "${XAUTHORITY+x}" ] && [ -r "$HOME/.Xauthority" ]; then',
              '    export XAUTHORITY="$HOME/.Xauthority"', 'fi']
    inherited = {"DISPLAY", "XAUTHORITY", "LANG", "PATH"}
    script.extend(f"export {quote(f'{key}={value}')}" for key, value in entry["env"].items()
                  if key not in inherited and not key.startswith("SSH_"))
    args = entry["args"]
    if "--runs" in args:
        runs = quote(args[args.index("--runs") + 1])
        script.extend(['if [ "${1-}" = mcp ]; then', '    for option do',
                       '        case $option in --runs|--runs=*) exec "$command" "$@";; --) break;; esac',
                       '    done', '    shift', f'    set -- mcp --runs {runs} "$@"', 'fi'])
    script.append('exec "$command" "$@"')
    first, body = b"#!/bin/sh\n", ("\n".join(script) + "\n").encode()
    wanted = first + seal((first, body)) + body
    if b"".join(lines) != wanted or not os.access(path, os.X_OK):
        home.mkdir(parents=True, exist_ok=True)
        make_directory(path.parent.parent)
        make_directory(path.parent)
        publish(path, lambda stream: stream.write(wanted), replace=present, mode=0o700)
    if not removing and str(path.parent) not in os.get_exec_path():
        print("Run Standpoint as ~/.local/bin/standpoint from this shell.")

try:
    sync_launcher()
except (OSError, ValueError, TypeError, KeyError, IndexError) as error:
    print(f"Could not manage the Standpoint command: {error}")
if sys.argv[4]:
    sys.exit(0)

if removing:
    candidates = [tag for tag in target.parent.iterdir() if tag != target.parent / "home"
                  and not tag.is_symlink() and (tag / "mcp.json").is_file()
                  and not (tag / "mcp.json").is_symlink()]
    candidates.sort(key=lambda tag: (tag / "mcp.json").stat().st_mtime_ns, reverse=True)
    page = next((page for tag in candidates if (page := packaged_page(tag)) is not None), None)
else:
    page = packaged_page(target)
    if page is None:
        print("This release has no packaged Standpoint skill.")
        sys.exit(0)
    bundle = target / "standpoint-skill.zip"
    present = bundle.exists()
    if bundle.is_symlink() or present and (not bundle.is_file() or not owned_zip(bundle.read_bytes())):
        print(f"Kept {bundle} (foreign, edited or symbolic link).")
    else:
        stream = BytesIO()
        with ZipFile(stream, "w") as archive:
            archive.writestr(ZipInfo("standpoint/SKILL.md"), page)
        data = stream.getvalue()
        comment = seal((data,))
        wanted = data[:-2] + len(comment).to_bytes(2, "little") + comment
        if not present or bundle.read_bytes() != wanted:
            publish(bundle, lambda out: out.write(wanted), replace=present)
        print(f"Import the skill manually from {bundle}.")

for client in (home / ".claude", home / ".codex"):
    if not client.exists() and not client.is_symlink():
        continue
    for name in ("standpoint", "sp"):
        folder = client / "skills" / name
        path = folder / "SKILL.md"
        try:
            parents = (client, folder.parent, folder)
            if any(parent.is_symlink() for parent in (*parents, path)):
                print(f"Kept {path} (symbolic link).")
                continue
            present = path.exists()
            if present:
                lines = path.read_bytes().splitlines(keepends=True) if path.is_file() else []
                if len(lines) < 2 or lines[1] != seal(lines[:1] + lines[2:]):
                    print(f"Kept {path} (foreign or edited).")
                    continue
            if removing and page is None:
                if present:
                    path.unlink()
                    print(f"Removed {path}.")
                remove_directory(folder)
                remove_directory(folder.parent)
                continue
            if removing and not present:
                continue
            text = page.replace(b"\nname: standpoint\n", b"\nname: " + name.encode() + b"\n", 1)
            first, rest = text.split(b"\n", 1)
            first += b"\n"
            wanted = first + seal((first, rest)) + rest
            if present and b"".join(lines) == wanted:
                print(f"Already installed {path}.")
                continue
            make_directory(folder.parent)
            make_directory(folder)
            publish(path, lambda stream: stream.write(wanted), replace=present)
            print(f"{'Updated' if present else 'Installed'} {path}.")
        except OSError as error:
            print(f"Could not manage {path}: {error}")
PY
}
profile_warning() {
    [ -d "$1" ] && [ ! -L "$1" ] || return 1
    if ! profiles=$(find "$1" -path '*/standpoint/browser-profiles/*' -prune -print); then
        say "Could not check for browser profiles in $1."
        return 2
    fi
    [ -n "$profiles" ] || return 1
    say "Browser profiles in $1:"
    say "$profiles"
    say "Close Chrome and the Standpoint sessions, then move these profiles to $shared/standpoint/browser-profiles."
    say "To remove this version and delete its local profiles, use --uninstall --tag ${1##*/} --delete-profiles."
}
kept_sessions() {
    # The resident of a kept session has its name after --keep, and runs from the version that opened it.
    find /proc -mindepth 2 -maxdepth 2 -name exe -lname "$(readlink -f -- "$1")/*" -printf '%h/cmdline\n' 2>/dev/null |
        while IFS= read -r words; do
            tr '\0' '\n' 2>/dev/null < "$words" | sed -n '/^--keep$/{n;p;q;}'
        done | sort -u
}
other_tag_installed() {
    for candidate in "$base"/*; do
        [ "$candidate" != "$base/home" ] && [ "$candidate" != "$base/$tag" ] &&
            [ ! -L "$candidate" ] && [ -f "$candidate/mcp.json" ] && return 0
    done
    return 1
}
next_step() {
    config=$base/$tag/mcp.json
    launcher=$(jq -er '.mcpServers.standpoint.command' "$config")
    timeout 5 "${launcher%/*}/python" -IB -c '
import json, os, sys
from standpoint.cli import _control_paths, _directory_fd, _parser
from standpoint.session import LaunchPrerequisiteError

with open(sys.argv[1]) as stream:
    entry = json.load(stream)["mcpServers"]["standpoint"]
os.environ.update(entry["env"])
try:
    _, runs = _control_paths(_parser().parse_args(entry["args"]))
    with _directory_fd(runs):
        pass
except LaunchPrerequisiteError as error:
    print(error.error_detail["next_action"], file=sys.stderr)
    sys.exit(1)
' "$config" || say "The printed entry's session directory check did not pass."
    say "Register the printed standpoint entry in your MCP client, then reload and check its status."
    sync_install_files || say "The Standpoint command and skill step did not finish."
    [ -z "$viewer" ] || say "For headless use, change --viewer desktop to --viewer none."
    if other_tag_installed; then
        say "Replace the older entry in your MCP client with the entry printed here, then remove the older version with --uninstall --tag OLD_TAG."
        for candidate in "$base"/*; do
            [ "$candidate" != "$base/home" ] && [ "$candidate" != "$base/$tag" ] &&
                [ ! -L "$candidate" ] && [ -f "$candidate/mcp.json" ] || continue
            profile_warning "$candidate" || :
        done
    fi
}
if [ -d "$base" ]; then lock_base; fi
shared=$base/home/config
if [ -z "$uninstall" ] && already_installed; then next_step; exit 0; fi
if [ -n "$uninstall" ] && [ -z "$tag" ]; then
    for candidate in "$base"/*; do
        [ "$candidate" != "$base/home" ] && [ ! -L "$candidate" ] && [ -f "$candidate/mcp.json" ] || continue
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
retained=
trap 'rm -rf -- "$work"
    if [ -n "$retained" ] && [ -d "$previous/tag" ] && [ -e "$target/$retained" ]; then
        mv -T -- "$target/$retained" "$previous/tag/$retained"
    fi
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
    kept=$(kept_sessions "$target")
    if [ -n "$kept" ]; then
        say "Kept sessions of this version still run:
$kept"
        say "End each one with: standpoint sessions close NAME. That discards its unsaved work. Then uninstall again."
        exit 1
    fi
    if [ -z "$delete_profiles" ]; then
        profile_status=0
        profile_warning "$target" || profile_status=$?
        [ "$profile_status" -eq 1 ] || exit 1
    fi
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
    if [ -d "$target" ]; then
        rm -rf -- "$target"
        sync_install_files || say "The Standpoint command and skill removal did not finish."
    fi
    say "Removed Standpoint $tag. Packages installed with apt and other tags stay."
    say "Persistent configuration stays at $base/home/config."
    if other_tag_installed; then
        say "If your MCP client still uses this tag's entry, replace it with the entry for the installed tag and reload it."
    else
        say "Remove the standpoint entry from your MCP client and reload it."
    fi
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
    "$root/install/linux/release.py" "$root/install/linux/wheel_backend.py" "$root/tools/check_pins.py" ||
    fail "Could not extract the release bootstrap."
if [ ! -d "$base" ]; then mkdir -p -- "$base"; fi
lock_base
shared=$base/home/config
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
    "$work/bootstrap.json" > "$work/mcp.json" ||
    fail "Bootstrap did not return an MCP entry."
cache=$previous/tag/mcp.json
if [ -n "$previous" ] && [ -f "$cache" ] && [ ! -L "$cache" ] &&
    jq -e '.mcpServers.standpoint.env | objects' "$cache" >/dev/null 2>&1; then
    jq -e --slurpfile cache "$cache" '
        $cache[0].mcpServers.standpoint.env as $old |
        .mcpServers.standpoint.env |=
            if ($old.XDG_CONFIG_HOME | strings | startswith("/")) // false then
                .XDG_CONFIG_HOME = $old.XDG_CONFIG_HOME
            else
                del(.XDG_CONFIG_HOME) + ($old | {HOME} | map_values(strings))
            end
        ' "$work/mcp.json" > "$work/repair.json"
    entry "$work/repair.json" > "$target/mcp.json"
    config=$(jq -r '.mcpServers.standpoint.env |
        (.XDG_CONFIG_HOME | strings) // (((.HOME | strings) // "") + "/.config")' "$target/mcp.json")
    # Move the retained config's top-level directory out of the repair backup.
    config=$(realpath -ms -- "$config")
    case $config in
        "$target") folder=standpoint ;;
        "$target"/*) folder=${config#"$target"/}; folder=${folder%%/*} ;;
        *) folder= ;;
    esac
    if [ -n "$folder" ] && [ -d "$previous/tag/$folder" ]; then
        [ ! -L "$previous/tag/$folder" ] && [ ! -e "$target/$folder" ] && [ ! -L "$target/$folder" ] ||
            fail "Could not retain the configuration directory at $config."
        retained=$folder
        mv -T -- "$previous/tag/$folder" "$target/$folder"
    fi
else
    shared_config
    entry "$work/mcp.json" "$shared" > "$target/mcp.json"
fi
if [ -n "$previous" ]; then
    mv -- "$previous/tag" "$target/previous"
fi
new_target=
cat "$target/mcp.json"
features
next_step
