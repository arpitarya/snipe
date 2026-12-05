#!/usr/bin/env python3
"""format-parity — how close `snipe format` is to Prettier and Black.

SR-FORMATTER promises Prettier-compatible JS/TS/JSON/CSS/SCSS/HTML/YAML/Markdown
and Black-compatible Python, "compatible" not "identical". This script
measures the gap on a pinned corpus and prints one table, which goes into
SR-FORMATTER's Consequences.

    python3 scripts/format-parity.py --binary target/release/snipe

The corpus is pinned by the commit it runs on:
  - every fenced example in `packs/**/*.md` (the rules' Do and Don't code),
    one file per block;
  - every tracked file of an L3 language outside `packs/`, `archive/` and
    `crates/*/tests/`.
Prettier and Black are run at the pinned versions below through `npx` and
`uvx`; they are measuring instruments only, never a snipe dependency (L2).
Each tool formats its own copy; a file either tool cannot format (a
fragment, a deliberate syntax error) is counted as skipped, not compared.
TOML has no Prettier or Black formatter and is left out.

`--corpus DIR` measures a directory of files instead — W-141's real-world
corpus, fetched by `scripts/format-corpus.py`; `--prettier` picks the
Prettier version (W-141 measures against 3.9.10).
"""
import argparse
import difflib
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

PRETTIER = "prettier@3.6.2"
BLACK = "black==25.9.0"

# fence tag -> (extension, reference tool)
FENCES = {
    "js": ("js", "prettier"), "jsx": ("jsx", "prettier"), "ts": ("ts", "prettier"), "tsx": ("tsx", "prettier"),
    "json": ("json", "prettier"), "css": ("css", "prettier"), "scss": ("scss", "prettier"), "html": ("html", "prettier"),
    "yaml": ("yaml", "prettier"), "py": ("py", "black"),
}
EXTENSIONS = {"js", "jsx", "mjs", "cjs", "ts", "tsx", "json", "css", "scss", "html", "yaml", "yml", "md", "py"}
LANGUAGE = {"js": "JS · JSX", "jsx": "JS · JSX", "mjs": "JS · JSX", "cjs": "JS · JSX", "ts": "TS · TSX", "tsx": "TS · TSX",
            "json": "JSON", "css": "CSS", "scss": "SCSS", "html": "HTML", "yaml": "YAML", "yml": "YAML", "md": "Markdown", "py": "Python"}
FENCE = re.compile(r"^```([a-z]+)\n(.*?)^```", re.M | re.S)


def corpus(repo: pathlib.Path, out: pathlib.Path) -> None:
    n = 0
    for md in sorted((repo / "packs").rglob("*.md")):
        for tag, body in FENCE.findall(md.read_text(encoding="utf-8")):
            if tag in FENCES:
                n += 1
                (out / f"pack-{n:05d}.{FENCES[tag][0]}").write_text(body, encoding="utf-8")
    tracked = subprocess.run(["git", "ls-files"], cwd=repo, capture_output=True, text=True, check=True).stdout.split()
    for rel in tracked:
        ext = rel.rsplit(".", 1)[-1]
        if ext not in EXTENSIONS or rel.startswith(("packs/", "archive/")) or "/tests/" in rel:
            continue
        dest = out / ("repo-" + rel.replace("/", "__"))
        shutil.copyfile(repo / rel, dest)


def run(cmd, cwd):
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--binary", required=True, help="the snipe binary to measure")
    ap.add_argument("--corpus", help="measure this directory's files instead of the repository's")
    ap.add_argument("--prettier", default=PRETTIER, help=f"the Prettier to measure against (default {PRETTIER})")
    ap.add_argument("--diffs", help="write each differing file's unified diff (Prettier's side first) into this directory")
    args = ap.parse_args()
    prettier = args.prettier if "@" in args.prettier else f"prettier@{args.prettier}"
    repo = pathlib.Path(__file__).resolve().parent.parent
    binary = pathlib.Path(args.binary).resolve()
    commit = run(["git", "rev-parse", "--short", "HEAD"], repo).stdout.strip()
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp)
        src = base / "src"
        src.mkdir()
        if args.corpus:
            for p in sorted(pathlib.Path(args.corpus).iterdir()):
                if p.is_file() and p.suffix.lstrip(".") in EXTENSIONS:
                    shutil.copyfile(p, src / p.name)
            commit = f"{args.corpus}"
        else:
            corpus(repo, src)
        files = sorted(p.name for p in src.iterdir())
        outs = {}
        for tool in ("snipe", "prettier", "black"):
            d = base / tool
            shutil.copytree(src, d)
            outs[tool] = d
        (outs["snipe"] / "snipe.toml").write_text("", encoding="utf-8")
        # Files a tool could not format, from its own report; they are
        # skipped, not compared.
        failed = set()
        r = run([str(binary), "format", "--no-cache", "."], outs["snipe"])
        current = None
        for line in r.stdout.splitlines():
            if line and not line[0].isspace():
                current = line.strip()
            elif "format/failed" in line and current:
                failed.add(current)
        # Prettier skips what it has no parser for (`.py`); a file it
        # cannot parse is reported on stderr and left as it was.
        r = run(["npx", "--yes", prettier, "--write", "--no-config", "--log-level", "warn", "."], outs["prettier"])
        if r.returncode not in (0, 2):
            sys.exit(f"format-parity: prettier failed:\n{r.stderr}")
        failed.update(m.group(1) for m in re.finditer(r"^\[error\] (?:\./)?([^:\s]+):", r.stderr, re.M))
        r = run(["uvx", BLACK, "--quiet", "."], outs["black"]) if any(f.endswith(".py") for f in files) else None
        if r and r.returncode not in (0, 123):
            sys.exit(f"format-parity: black failed:\n{r.stderr}")
        if r:
            failed.update(m.group(1) for m in re.finditer(r"^error: cannot format (?:\./)?([^:\s]+):", r.stderr, re.M))

        rows = {}
        for f in files:
            ext = f.rsplit(".", 1)[-1]
            ref = "black" if ext == "py" else "prettier"
            ours = (outs["snipe"] / f).read_text(encoding="utf-8")
            theirs = (outs[ref] / f).read_text(encoding="utf-8")
            row = rows.setdefault((LANGUAGE[ext], ref), {"files": 0, "same": 0, "lines": 0, "same_lines": 0, "skipped": 0})
            if f in failed:
                row["skipped"] += 1
                continue
            row["files"] += 1
            row["same"] += ours == theirs
            if args.diffs and ours != theirs:
                d = pathlib.Path(args.diffs)
                d.mkdir(parents=True, exist_ok=True)
                diff = difflib.unified_diff(theirs.splitlines(True), ours.splitlines(True), f"{ref}/{f}", f"snipe/{f}")
                (d / f"{f}.diff").write_text("".join(diff), encoding="utf-8")
            a, b = ours.splitlines(), theirs.splitlines()
            matcher = difflib.SequenceMatcher(None, a, b, autojunk=False)
            row["lines"] += max(len(a), len(b))
            row["same_lines"] += sum(m.size for m in matcher.get_matching_blocks())
    print(f"Corpus: {'commit ' if not args.corpus else ''}{commit}, {len(files)} files; {prettier}, {BLACK}.\n")
    print("| language | vs | files compared | identical files | identical lines | skipped |")
    print("|---|---|---|---|---|---|")
    for (lang, ref), r in sorted(rows.items()):
        pf = 100.0 * r["same"] / r["files"] if r["files"] else 0.0
        pl = 100.0 * r["same_lines"] / r["lines"] if r["lines"] else 0.0
        print(f"| {lang} | {ref.capitalize()} | {r['files']} | {pf:.1f} % | {pl:.1f} % | {r['skipped']} |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
