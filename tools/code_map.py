"""Generate or check the maintenance map against Product source declarations."""

import argparse
import ast
from collections import defaultdict
import difflib
import json
import os
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
CONTRACT = "contracts/code_map.json"
DOCUMENT = "docs/CODE_MAP.md"
LANGUAGES = {".py", ".rs", ".sh"}
RUST_TRIVIA = re.compile(
    r'//[^\n]*|/\*|r(?P<hash>\#*)".*?"(?P=hash)|"(?:\\.|[^"\\])*"'
    r"|'(?:\\(?:u\{[^}]*\}|x..|.)|[^'\\\n])'",
    re.DOTALL,
)
BLOCK_COMMENT = re.compile(r"/\*|\*/")
RUST_ITEMS = re.compile(
    r"^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:(?:async|unsafe|const|extern)\s+)*"
    r"(?:(?P<kind>fn|struct|enum|trait|type|mod|const|static|union)\s+(?P<name>\w+)"
    r"|impl(?:<[^\n]*?>)?\s+(?P<impl>[^{};]+)(?=\{)"
    r"|let (?:mut )?(?P<local>\w+)\s*[:=])|[{};]",
    re.MULTILINE,
)
SHELL_FUNCTION = re.compile(r"^\s*(?:function\s+)?([\w-]+)\s*\(\s*\)\s*\{", re.MULTILINE)


def source_paths(root):
    for directory, dirs, names in os.walk(root):
        dirs[:] = [name for name in dirs
                   if (name == ".github" or not name.startswith("."))
                   and name != "__pycache__"]
        if Path(directory) == root:
            dirs[:] = [name for name in dirs if name not in {"build", "dist", "target", "venv"}]
        for name in names:
            path = (Path(directory) / name).relative_to(root)
            if path.suffix in LANGUAGES or (
                path.parent == Path(".github/workflows") and path.suffix in {".yaml", ".yml"}
            ):
                yield path.as_posix()


def python_symbols(statements, scope=""):
    for node in statements:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            name = scope + node.name
            yield node.name, name, node.lineno
            yield from python_symbols(node.body, name + ".")
        else:
            for field in ("body", "orelse", "finalbody", "handlers", "cases"):
                children = getattr(node, field, None)
                if isinstance(children, list):
                    yield from python_symbols(children, scope)


def rust_code(text):
    """Blank strings and comments, including nested block comments, without moving lines."""
    index = 0
    pieces = []
    while match := RUST_TRIVIA.search(text, index):
        start, end = match.span()
        if match[0] == "/*":
            depth = 1
            for delimiter in BLOCK_COMMENT.finditer(text, end):
                depth += 1 if delimiter[0] == "/*" else -1
                end = delimiter.end()
                if not depth:
                    break
            if depth:
                raise ValueError("unclosed Rust block comment")
        pieces.extend((text[index:start], re.sub(r"[^\n]", " ", text[start:end])))
        index = end
    return "".join(pieces) + text[index:]


def rust_symbols(text):
    code = rust_code(text)
    scopes = []
    pending = ""
    depth = 0
    line = 1
    offset = 0
    for match in RUST_ITEMS.finditer(code):
        line += code.count("\n", offset, match.start())
        offset = match.start()
        if name := match["name"]:
            yield name, "::".join([*(scope for _, scope in scopes), name]), line
            if match["kind"] in {"mod", "trait", "fn"}:
                pending = name
        elif header := match["impl"]:
            target = header.split(" where ", 1)[0].rsplit(" for ", 1)[-1].strip()
            pending = target.split("<", 1)[0].rsplit("::", 1)[-1].strip()
        elif local := match["local"]:
            yield None, "::".join([*(scope for _, scope in scopes), local]), line
        elif match[0] == "{":
            depth += 1
            if pending:
                scopes.append((depth, pending))
                pending = ""
        elif match[0] == "}":
            if scopes and scopes[-1][0] == depth:
                scopes.pop()
            depth -= 1
        else:
            pending = ""


def index_symbols(path, text):
    if path.endswith(".py"):
        declarations = python_symbols(ast.parse(text, filename=path).body)
    elif path.endswith(".rs"):
        declarations = rust_symbols(text)
    else:
        declarations = ((m[1], m[1], text.count("\n", 0, m.start(1)) + 1)
                        for m in SHELL_FUNCTION.finditer(text)) if path.endswith(".sh") else ()
    index = defaultdict(list)
    for name, qualified, line in declarations:
        if name is not None:
            index[name].append(line)
        if qualified != name:
            index[qualified].append(line)
    return index


def render(root, contract):
    files = contract["files"]
    actual = set(source_paths(root))
    errors = [f"{path}: missing source" for path in sorted(files.keys() - actual)]
    errors += [f"{path}: new source" for path in sorted(actual - files.keys())]
    if errors:
        raise ValueError("\n".join(errors))

    sources = {}
    symbols = {}

    def locate(path, symbol, entry):
        if path not in sources:
            raise ValueError(f"{entry}: linked file {path} is missing from the source inventory")
        if path not in symbols:
            symbols[path] = index_symbols(path, sources[path])
        matches = symbols[path].get(symbol, ())
        if len(matches) != 1:
            problem = "ambiguous" if matches else "missing"
            raise ValueError(f"{entry}: {problem} symbol {path}::{symbol}")
        return matches[0]

    for path in files:
        sources[path] = (root / path).read_text(encoding="utf-8")
    rows = ["# Standpoint code map", "", *contract["guide"], "", "## Source inventory", ""]
    for path, file in sorted(files.items()):
        size = len(sources[path].splitlines())
        regions = file.get("regions", [])
        if not regions and size > 800:
            raise ValueError(f"{path}: {size} lines need regions")
        rows.extend((f"### `{path}`", "", file["purpose"], ""))
        if not regions:
            continue
        anchors = [locate(path, region["start"], path) for region in regions]
        starts = [1, *anchors[1:]]
        ends = [*(line - 1 for line in anchors[1:]), size]
        for i, (start, end, anchor, region) in enumerate(zip(starts, ends, anchors, regions)):
            symbol = region["start"]
            entry = f"{path}::{symbol}"
            if i and anchors[i - 1] >= anchor:
                raise ValueError(f"{path}: regions {regions[i - 1]['start']} and {symbol} out of order")
            if end - start + 1 > 1200:
                raise ValueError(f"{entry}: region {start}–{end} exceeds 1200 lines")
            related = []
            for other, name in region.get("links", []):
                line = locate(other, name, entry)
                related.append(f"[`{Path(other).name}::{name}`](../{other}#L{line})")
            detail = region["summary"]
            if invariant := region.get("invariant"):
                detail += f" **Keep** {invariant}"
            if related:
                detail += " " + ", ".join(related)
            rows.append(f"- {start}–{end} [`{symbol}`](../{path}#L{anchor}) {detail}")
        rows.append("")
    return "\n".join(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--emit", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = parser.parse_args()
    target = ROOT / DOCUMENT
    try:
        contract = json.loads((ROOT / CONTRACT).read_bytes())
        expected = render(ROOT, contract).encode()
        if args.emit:
            target.write_bytes(expected)
            return 0
        current = target.read_bytes() if target.is_file() else b""
        if current == expected:
            return 0
        print(f"{DOCUMENT}: stale or missing. Run python3 -IB tools/code_map.py --emit.", file=sys.stderr)
        if current:
            sys.stderr.writelines(difflib.unified_diff(
                current.decode(errors="replace").splitlines(keepends=True),
                expected.decode().splitlines(keepends=True), DOCUMENT, "generated map", n=1,
            ))
    except (OSError, ValueError, SyntaxError, KeyError) as error:
        print(f"code map: {error}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
