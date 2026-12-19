#!/usr/bin/env python3
"""Assemble and check every snipe package (SR-PACKAGES decisions 3-9; L6).

The release publishes exactly what this script assembles, and nothing is
compiled here: the eight binaries and the eight engine wheels come from the
build jobs in `.github/workflows/ci.yml`.

    package.py prepare-wheel                 copy LICENSE and README into packaging/python for maturin
    package.py extract WHEEL OUTDIR          take the binary out of a maturin wheel (the npm copy)
    package.py assemble --bins B --wheels W --out dist
                                             build every npm tarball, the pack wheels and the skills wheel; copy the 8 engine wheels
    package.py stage-skills OUTDIR           the skills package's folder, as both registries ship it (W-77)
    package.py check dist                    the release checks, against what was assembled
    package.py sync-dev-core                 copy the dev-server plugins' shared source into each package (W-49)
    package.py names                         every name snipe publishes (SR-PACKAGES §1)

`--bins` holds one folder per platform key (`linux-x64-gnu/snipe`, ...),
`--wheels` the maturin wheels. Python 3.9 syntax (work/MACHINE.md).
"""
from __future__ import annotations

import argparse
import fnmatch
import base64
import concurrent.futures
import gzip
import hashlib
import io
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import version as versionmod  # noqa: E402

ROOT = versionmod.ROOT
LICENCE = "MIT"
LICENCE_FILES = ("LICENSE",)
SCHEMA = ROOT / "crates" / "snipe-config" / "snipe.schema.json"  # shipped in npm snipe (SR-PACKAGES decision 3)
REPO = "https://github.com/arpitarya/snipe"
PACK_TABLE = ROOT / "crates" / "snipe-rules" / "src" / "pack.rs"

# The skills package (W-77; SR-PACKAGES decision 3b, SR-AGENT-SURFACES decision 8):
# every agent file snipe writes, `templates/agents/` byte for byte, plus a
# manifest naming its version — the same files on npm and PyPI. Its one runtime
# dependency is snipe at the exact same version (L11's list, D-35).
SKILLS_SRC = ROOT / "templates" / "agents"
SKILLS_README = ROOT / "packaging" / "npm" / "skills" / "README.md"
SKILLS_NPM = "@snipelint/skills"
SKILLS_PYPI = "snipelint-skills"
SKILLS_MODULE = "snipelint_skills"
SKILLS_MANIFEST = "snipelint-skills.json"  # read by crates/snipe-agents/src/package.rs
SKILLS_DESC = "snipe's agent files — skills, steering, instructions, hooks, MCP registration — for the snipe of the same version"

# The npm-only dev-server plugins (W-49, SR-PACKAGES decision 3a). Each is one folder
# under packaging/npm/ holding index.js, index.d.ts and README.md; the shared
# `dev-core/core.js` (and, for Next, the webpack plugin) is copied in by
# `sync-dev-core`, so each package has no dependency (L6 decision 4).
DEV_PLUGINS = {
    "vite-plugin": ("@snipelint/vite-plugin", "snipe's findings in Vite's overlay and terminal; fails vite build on an error"),
    "webpack-plugin": ("@snipelint/webpack-plugin", "snipe's findings as webpack and Rspack errors and warnings; fails the build on an error"),
    "next": ("@snipelint/next", "withSnipe(nextConfig): snipe's findings in next dev, and next build fails on an error"),
}
DEV_SHARED = {  # destination (relative to packaging/npm) -> source
    "vite-plugin/core.js": "dev-core/core.js",
    "webpack-plugin/core.js": "dev-core/core.js",
    "next/core.js": "dev-core/core.js",
    "next/plugin.js": "webpack-plugin/index.js",
}
NPM_DIR = ROOT / "packaging" / "npm"

# The providers (W-145; SR-PACKAGES decision 3c, SR-RULE-PACKS decision 19): npm
# only, one folder each under packaging/npm/ holding index.mjs and README.md. A
# provider's one declared dependency is a peer dependency on the package it reads
# in the project (L11's list); the pack that names it in `providers` depends on it
# at exactly the release's version. pack.rs's FIRST_PARTY_PROVIDERS is the list.
PROVIDERS = {
    "provider-tailwind": ("@snipelint/provider-tailwind", "tailwind", {"tailwindcss": ">=4.0.0"},
                          "Builds the tailwind pack's class table from the project's own tailwindcss, for snipe"),
}


def read_providers() -> dict[str, str]:
    """FIRST_PARTY_PROVIDERS in pack.rs: npm name -> the pack it serves."""
    text = PACK_TABLE.read_text(encoding="utf-8")
    body = text[text.index("pub const FIRST_PARTY_PROVIDERS"):]
    body = body[:body.index("];")]
    got = dict(re.findall(r'\("(@snipelint/provider-[a-z-]+)", "([a-z-]+)"\)', body))
    want = {name: pack for name, pack, _, _ in PROVIDERS.values()}
    if got != want:
        sys.exit(f"✗ FIRST_PARTY_PROVIDERS in {PACK_TABLE.relative_to(ROOT)} names {got}, scripts/package.py {want}")
    return got


def pack_providers(name: str) -> list[str]:
    """The providers a pack's manifest names (`providers = [...]`)."""
    text = (ROOT / "packs" / name / "snipe-pack.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^providers = \[([^\]]*)\]', text)
    return re.findall(r'"([^"]+)"', m.group(1)) if m else []


def sync_dev_core(check: bool = False) -> list[str]:
    """Copy the shared dev-plugin sources into place; with `check`, only report the copies that differ."""
    stale = []
    for dst, src in DEV_SHARED.items():
        want = (NPM_DIR / src).read_bytes()
        d = NPM_DIR / dst
        if not d.is_file() or d.read_bytes() != want:
            stale.append(f"packaging/npm/{dst} differs from packaging/npm/{src}")
            if not check:
                d.write_bytes(want)
    return stale


def read_packs() -> tuple[tuple[str, ...], tuple[str, ...]]:
    """Which first-party pack is published on which registry: read from
    FIRST_PARTY_PACKS in pack.rs, the one list (L6 decision 11; the
    decider's ruling of 2026-10-24), so the engine and the release never
    disagree. Returns (on npm, on PyPI), in the table's order."""
    text = PACK_TABLE.read_text(encoding="utf-8")
    body = text[text.index("pub const FIRST_PARTY_PACKS"):]
    body = body[:body.index("];")]
    npm: list[str] = []
    pypi: list[str] = []
    for kind, short in re.findall(r'\b(both|npm_only|pypi_only)\("([a-z-]+)"', body):
        if kind in ("both", "npm_only"):
            npm.append(short)
        if kind in ("both", "pypi_only"):
            pypi.append(short)
    folders = sorted(p.parent.name for p in (ROOT / "packs").glob("*/snipe-pack.toml"))
    if not npm or sorted(set(npm) | set(pypi)) != folders:
        sys.exit(f"✗ FIRST_PARTY_PACKS in {PACK_TABLE.relative_to(ROOT)} names {sorted(set(npm) | set(pypi))}, packs/ holds {folders}")
    return tuple(npm), tuple(pypi)


NPM_PACKS, PYPI_PACKS = read_packs()
PACKS = tuple(dict.fromkeys(NPM_PACKS + PYPI_PACKS))

# The data packages (L6 decision 15; W-208): `data-packages/<short>/` as
# `@snipelint/data-<short>` and `snipelint-data-<short>`, the same files on both.
# Each is on its own `YYYY.M.D` version line, the table's own `version`; the
# engine finds them as `node_modules/@snipelint/data-<short>/` or
# `<site-packages>/snipelint_data_<short>/`, each holding `data/<short>.json`.
DATA_SRC = ROOT / "data-packages"
# short -> the SPDX licence of what the package holds: snipe's MIT, and the
# licence of the data a generated table is derived from (its NOTICE has the text).
DATA_LICENCES = {
    "browsers": "MIT",
    "confusables": "MIT AND Unicode-3.0",
    "polyfills": "MIT",
    "python-deprecations": "MIT AND PSF-2.0",
}


def read_data_packages() -> tuple[str, ...]:
    """The folders of `data-packages/`, which must be exactly DATA_LICENCES' keys."""
    got = tuple(sorted(p.parent.parent.name for p in DATA_SRC.glob("*/data/*.json")))
    if got != tuple(sorted(DATA_LICENCES)):
        sys.exit(f"✗ data-packages/ holds {list(got)}, scripts/package.py DATA_LICENCES names {sorted(DATA_LICENCES)}")
    return got


DATA_PACKAGES = read_data_packages()


def data_module(short: str) -> str:
    """`python-deprecations` is `snipelint_data_python_deprecations` (the engine's lookup)."""
    return "snipelint_data_" + short.replace("-", "_")


def data_version(short: str) -> str:
    """The table's own `version`, `YYYY.M.D` (L6 decision 15): the package's version."""
    table = json.loads((DATA_SRC / short / "data" / f"{short}.json").read_text(encoding="utf-8"))
    v = str(table.get("version", ""))
    if not re.fullmatch(r"\d{4}\.\d{1,2}\.\d{1,2}", v):
        sys.exit(f"✗ data-packages/{short}/data/{short}.json: version {v!r} is not YYYY.M.D (L6 decision 15)")
    return v


def data_description(short: str) -> str:
    """The README's first paragraph after its title, on one line."""
    text = (DATA_SRC / short / "README.md").read_text(encoding="utf-8")
    paras = [p.strip() for p in text.split("\n\n") if p.strip() and not p.lstrip().startswith("#")]
    return re.sub(r"\s+", " ", paras[0]) if paras else f"snipe's {short} table"


def stage_data(short: str, stage: pathlib.Path) -> pathlib.Path:
    """`data-packages/<short>/` plus the licence files: what both registries' copies hold."""
    d = stage / f"data-{short}"
    shutil.copytree(DATA_SRC / short, d, ignore=shutil.ignore_patterns(".*"))
    copy_licences(d)
    return d


def data_manifest(short: str) -> dict:
    m = base_manifest(f"@snipelint/data-{short}", data_version(short), data_description(short))
    m["license"] = DATA_LICENCES[short]
    m["keywords"] = ["snipe", "snipe-data", "snipelint"]
    return m

# key -> (npm os, npm cpu, npm libc or None, Rust target, wheel platform-tag pattern)
TARGETS = {
    "darwin-arm64": ("darwin", "arm64", None, "aarch64-apple-darwin", r"macosx_\d+_\d+_arm64"),
    "darwin-x64": ("darwin", "x64", None, "x86_64-apple-darwin", r"macosx_\d+_\d+_x86_64"),
    "linux-x64-gnu": ("linux", "x64", "glibc", "x86_64-unknown-linux-gnu", r"manylinux_2_17_x86_64(\.manylinux2014_x86_64)?"),
    "linux-arm64-gnu": ("linux", "arm64", "glibc", "aarch64-unknown-linux-gnu", r"manylinux_2_17_aarch64(\.manylinux2014_aarch64)?"),
    "linux-x64-musl": ("linux", "x64", "musl", "x86_64-unknown-linux-musl", r"musllinux_1_2_x86_64"),
    "linux-arm64-musl": ("linux", "arm64", "musl", "aarch64-unknown-linux-musl", r"musllinux_1_2_aarch64"),
    "win32-x64": ("win32", "x64", None, "x86_64-pc-windows-msvc", r"win_amd64"),
    "win32-arm64": ("win32", "arm64", None, "aarch64-pc-windows-msvc", r"win_arm64"),
}
ZIP_DATE = (1980, 1, 1, 0, 0, 0)
# npm's own fixed mtime for tarball entries (1985-10-26T08:15:00Z).
NPM_MTIME = 499162500


def fail(msg: str) -> None:
    print("✗ " + msg, file=sys.stderr)
    sys.exit(1)


def exe(key: str) -> str:
    return "snipe.exe" if key.startswith("win32") else "snipe"


def pep440(v: str) -> str:
    """Cargo's `0.2.0-beta.1` is PyPI's `0.2.0b1` (maturin converts the same way)."""
    m = re.match(r"^(\d+\.\d+\.\d+)(?:-(alpha|beta|rc)\.(\d+))?$", v)
    if not m:
        fail(f"version {v} has no PyPI form (use -alpha.N, -beta.N or -rc.N)")
    core, pre, n = m.groups()
    return core + ({"alpha": "a", "beta": "b", "rc": "rc"}[pre] + n if pre else "")


def pack_meta(name: str) -> dict:
    text = (ROOT / "packs" / name / "snipe-pack.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^description = "([^"]*)"', text)
    return {"description": m.group(1) if m else f"snipe's {name} rules"}


def write_json(path: pathlib.Path, obj: dict) -> None:
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def copy_licences(dest: pathlib.Path) -> None:
    for f in LICENCE_FILES:
        shutil.copyfile(ROOT / f, dest / f)


def base_manifest(name: str, v: str, description: str) -> dict:
    return {
        "name": name,
        "version": v,
        "description": description,
        "license": LICENCE,
        "repository": {"type": "git", "url": f"git+{REPO}.git"},
        "homepage": REPO,
    }


def pack_manifest(name: str, v: str, suffix: str = "", description: str = "") -> dict:
    """A rule pack's package.json (decision 9). `suffix` is `-fux-index` for the
    optional index package beside a pack (L6 decision 12, `scripts/fux-index.py`)."""
    m = base_manifest(f"@snipelint/rules-{name}{suffix}", v, description or pack_meta(name)["description"])
    m["keywords"] = ["snipe", "snipe-pack", "lint-rules"] + (["fux", "fux-index"] if suffix else [])
    # A pack depends on its own provider, at exactly this version, and on
    # nothing else (L6 decision 4); its index package depends on nothing.
    if not suffix and (providers := pack_providers(name)):
        m["dependencies"] = {p: v for p in providers}
    return m


# ── prepare-wheel / extract ────────────────────────────────────────────────


def prepare_wheel() -> None:
    dest = ROOT / "packaging" / "python"
    copy_licences(dest)
    shutil.copyfile(ROOT / "packaging" / "README.md", dest / "README.md")
    print("✔ packaging/python: LICENSE, README.md")


def wheel_binary(wheel: pathlib.Path) -> tuple[str, bytes]:
    with zipfile.ZipFile(wheel) as z:
        hits = [n for n in z.namelist() if re.search(r"\.data/scripts/snipe(\.exe)?$", n)]
        if len(hits) != 1:
            fail(f"{wheel.name}: expected one snipe binary under .data/scripts/, found {hits}")
        return hits[0], z.read(hits[0])


def extract(wheel: pathlib.Path, outdir: pathlib.Path) -> None:
    name, data = wheel_binary(wheel)
    outdir.mkdir(parents=True, exist_ok=True)
    target = outdir / pathlib.PurePosixPath(name).name
    target.write_bytes(data)
    target.chmod(0o755)
    print(f"✔ {target} ({len(data)} bytes) from {wheel.name}")


# ── assemble ───────────────────────────────────────────────────────────────


def npm_pack(pkg_dir: pathlib.Path, dest: pathlib.Path) -> None:
    npm = shutil.which("npm") or fail("npm is not on PATH")
    subprocess.run([npm, "pack", "--pack-destination", str(dest), "--silent"], cwd=pkg_dir, check=True, stdout=subprocess.DEVNULL)


def stage_pack(name: str, stage: pathlib.Path) -> pathlib.Path:
    """`packs/<name>/` copied to `stage/rules-<name>/` with the licence files: what
    every registry's copy of the pack holds (decision 9). The one pack builder —
    `assemble` and `scripts/build-packs.py` both stage through here (W-27)."""
    d = stage / f"rules-{name}"
    shutil.copytree(ROOT / "packs" / name, d, ignore=shutil.ignore_patterns(".*"))
    copy_licences(d)
    return d


def pack_tarball(name: str, v: str, src: pathlib.Path, dest: pathlib.Path, suffix: str = "", description: str = "") -> pathlib.Path:
    """`@snipelint/rules-<name>` as an npm tarball: `package/` is the staged folder plus
    its package.json. Written here, not by `npm pack`, so it is byte-for-byte the
    same wherever it is built: fixed mtimes and modes, sorted entries, gzip mtime 0."""
    # npm names a scoped package's tarball without the `@` and with `-` for `/`.
    return data_tarball(pack_manifest(name, v, suffix, description), src, dest / f"snipelint-rules-{name}{suffix}-{v}.tgz")


def data_tarball(manifest: dict, src: pathlib.Path, out: pathlib.Path) -> pathlib.Path:
    """A data-only npm tarball, reproducible (see pack_tarball)."""
    entries = [(f.relative_to(src).as_posix(), f.read_bytes()) for f in src.rglob("*") if f.is_file()]
    entries.append(("package.json", (json.dumps(manifest, indent=2) + "\n").encode("utf-8")))
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for rel, data in sorted(entries):
            info = tarfile.TarInfo("package/" + rel)
            info.size = len(data)
            info.mtime = NPM_MTIME
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(data))
    with open(out, "wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as gz:
        gz.write(buf.getvalue())
    return out


def pack_module(name: str) -> str:
    """The Python package a pack's wheel installs, and its wheel's file-name
    distribution: `security-js` is `snipelint_rules_security_js` (the engine's
    FirstPartyPack::module; PEP 427 escapes `-` in a wheel name)."""
    return "snipelint_rules_" + name.replace("-", "_")


def wheel_for_pack(name: str, v: str, src: pathlib.Path, dest: pathlib.Path, suffix: str = "", description: str = "") -> pathlib.Path:
    """One pure py3-none-any wheel: package `snipelint_rules_<name>` holds the pack folder.
    With `suffix="-fux-index"` it is `snipelint_rules_<name>_fux_index` holding a Fux
    index segment (L6 decision 12)."""
    dist = pack_module(name) + suffix.replace("-", "_")
    return data_wheel(dist, f"snipelint-rules-{name}{suffix}", pep440(v), description or pack_meta(name)["description"], src, dest)


def data_wheel(dist: str, name: str, pv: str, summary: str, src: pathlib.Path, dest: pathlib.Path, requires: tuple[str, ...] = (), licence: str = LICENCE) -> pathlib.Path:
    """One pure py3-none-any wheel whose package `dist` is the folder `src`, reproducible.
    `requires` are its Requires-Dist lines: none but the skills package's (W-77)."""
    info = f"{dist}-{pv}.dist-info"
    readme = (src / "README.md").read_text(encoding="utf-8")
    metadata = "\n".join([
        "Metadata-Version: 2.4",
        f"Name: {name}",
        f"Version: {pv}",
        f"Summary: {summary}",
        f"License-Expression: {licence}",
        *[f"License-File: {f}" for f in LICENCE_FILES],
        f"Project-URL: Repository, {REPO}",
        "Requires-Python: >=3.11",
        *[f"Requires-Dist: {r}" for r in requires],
        "Description-Content-Type: text/markdown",
        "",
        readme,
    ])
    wheel_txt = "Wheel-Version: 1.0\nGenerator: snipe scripts/package.py\nRoot-Is-Purelib: true\nTag: py3-none-any\n"
    entries: list[tuple[str, bytes]] = []
    for f in sorted(p for p in src.rglob("*") if p.is_file()):
        entries.append((f"{dist}/{f.relative_to(src).as_posix()}", f.read_bytes()))
    entries.append((f"{info}/METADATA", metadata.encode()))
    entries.append((f"{info}/WHEEL", wheel_txt.encode()))
    for f in LICENCE_FILES:
        entries.append((f"{info}/licenses/{f}", (ROOT / f).read_bytes()))
    record = io.StringIO()
    for path, data in entries:
        digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        record.write(f"{path},sha256={digest},{len(data)}\n")
    record.write(f"{info}/RECORD,,\n")
    entries.append((f"{info}/RECORD", record.getvalue().encode()))
    out = dest / f"{dist}-{pv}-py3-none-any.whl"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for path, data in entries:
            zi = zipfile.ZipInfo(path, ZIP_DATE)
            zi.external_attr = 0o644 << 16
            zi.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(zi, data)
    return out


def stage_skills(stage: pathlib.Path) -> pathlib.Path:
    """The skills package's folder: `templates/agents/` byte for byte, the licence,
    the README and the manifest the engine reads its version from (W-77). The same
    files go to npm (plus package.json) and to PyPI (as `snipelint_skills/`)."""
    v = versionmod.read_version()
    d = stage / "skills"
    shutil.copytree(SKILLS_SRC, d, ignore=shutil.ignore_patterns(".*"))
    for own in (SKILLS_MANIFEST, *LICENCE_FILES, "README.md", "package.json"):
        if (SKILLS_SRC / own).exists():
            fail(f"templates/agents/{own} would be taken for the package's own file")
    copy_licences(d)
    shutil.copyfile(SKILLS_README, d / "README.md")
    (d / SKILLS_MANIFEST).write_text(skills_manifest(v), encoding="utf-8")
    return d


def skills_manifest(v: str) -> str:
    """The manifest at the package's root: the Cargo version, on both registries."""
    return json.dumps({"name": SKILLS_PYPI, "version": v}, indent=2) + "\n"


def skills_npm_manifest(v: str) -> dict:
    m = base_manifest(SKILLS_NPM, v, SKILLS_DESC)
    m["keywords"] = ["snipe", "agent-skills", "claude-code", "copilot", "kiro", "codex"]
    m["dependencies"] = {"snipelint": v}  # the one runtime dependency, exact (SR-PACKAGES decision 3b)
    return m


def assemble(bins: pathlib.Path, wheels: pathlib.Path, out: pathlib.Path) -> None:
    bins, wheels, out = bins.resolve(), wheels.resolve(), out.resolve()  # npm pack runs in each package folder
    v = versionmod.read_version()
    if out.exists():
        shutil.rmtree(out)
    stage, npm_out, pypi_out = out / "stage", out / "npm", out / "pypi"
    for d in (stage, npm_out, pypi_out):
        d.mkdir(parents=True)
    to_pack: list[pathlib.Path] = []

    # @snipelint/cli-<key> ×8: the binary and nothing else (decision 4)
    got = sorted(p.name for p in bins.iterdir() if p.is_dir()) if bins.is_dir() else []
    if got != sorted(TARGETS):
        fail(f"--bins must hold exactly the eight platform folders; missing {sorted(set(TARGETS) - set(got))}, extra {sorted(set(got) - set(TARGETS))}")
    for key, (os_, cpu, libc, triple, _) in TARGETS.items():
        d = stage / f"cli-{key}"
        d.mkdir()
        b = bins / key / exe(key)
        if not b.is_file():
            fail(f"{b} is missing")
        shutil.copyfile(b, d / exe(key))
        (d / exe(key)).chmod(0o755)
        copy_licences(d)
        (d / "README.md").write_text(f"# @snipelint/cli-{key}\n\nThe snipe binary for `{triple}`. Install `snipelint`, not this package — npm picks this one for you.\n", encoding="utf-8")
        m = base_manifest(f"@snipelint/cli-{key}", v, f"The snipe binary for {key}")
        m.update({"os": [os_], "cpu": [cpu], "files": [exe(key), *LICENCE_FILES], "preferUnplugged": True})
        if libc:
            m["libc"] = [libc]
        write_json(d / "package.json", m)
        to_pack.append(d)

    # npm snipe: launcher, API, types; optionalDependencies only (decision 3)
    d = stage / "snipe"
    shutil.copytree(ROOT / "packaging" / "npm" / "snipe", d)
    shutil.copyfile(ROOT / "packaging" / "README.md", d / "README.md")
    shutil.copyfile(SCHEMA, d / "snipe.schema.json")  # the config schema (SR-CONFIG decision 6)
    copy_licences(d)
    m = base_manifest("snipelint", v, "A linter and formatter whose rules are Markdown files")
    m.update({
        "type": "module",
        "bin": {"snipe": "bin/snipe.js"},
        "main": "index.js",
        "types": "index.d.ts",
        "exports": {".": {"types": "./index.d.ts", "default": "./index.js"}, "./package.json": "./package.json", "./snipe.schema.json": "./snipe.schema.json"},
        "files": ["bin/", "index.js", "index.d.ts", "snipe.schema.json", *LICENCE_FILES],
        "engines": {"node": ">=22"},
        "keywords": ["linter", "formatter", "eslint", "ruff", "prettier"],
        "optionalDependencies": {f"@snipelint/cli-{k}": v for k in TARGETS},
    })
    write_json(d / "package.json", m)
    to_pack.append(d)

    # the dev-server plugins, npm only, no dependencies (decision 3a)
    stale = sync_dev_core(check=True)
    if stale:
        fail("run `python3 scripts/package.py sync-dev-core`:\n  " + "\n  ".join(stale))
    for folder, (pname, desc) in DEV_PLUGINS.items():
        d = stage / folder
        shutil.copytree(NPM_DIR / folder, d)
        copy_licences(d)
        m = base_manifest(pname, v, desc)
        m.update({
            "type": "module",
            "main": "index.js",
            "types": "index.d.ts",
            "exports": {".": {"types": "./index.d.ts", "default": "./index.js"}, "./package.json": "./package.json"},
            "files": [f.name for f in sorted(d.iterdir()) if f.suffix in (".js", ".ts", ".md")] + list(LICENCE_FILES),
            "engines": {"node": ">=22"},
            "keywords": ["snipe", "linter", "dev-server"],
        })
        write_json(d / "package.json", m)
        to_pack.append(d)

    # the providers, npm only: a peer dependency on what they read (decision 3c)
    read_providers()
    for folder, (pname, _, peers, desc) in PROVIDERS.items():
        d = stage / folder
        shutil.copytree(NPM_DIR / folder, d)
        copy_licences(d)
        m = base_manifest(pname, v, desc)
        m.update({
            "type": "module",
            "main": "index.mjs",
            "exports": {".": "./index.mjs", "./package.json": "./package.json"},
            "files": ["index.mjs", "README.md", *LICENCE_FILES],
            "engines": {"node": ">=22"},
            "keywords": ["snipe", "snipe-provider"],
            "peerDependencies": peers,
        })
        write_json(d / "package.json", m)
        to_pack.append(d)

    # the rule packs, each on the registries pack.rs names, the same files
    # on both where it is on both (decision 9, L6 decision 11)
    for name in PACKS:
        pd = stage_pack(name, stage)
        if name in PYPI_PACKS:
            wheel_for_pack(name, v, pd, pypi_out)
        if name in NPM_PACKS:
            pack_tarball(name, v, pd, npm_out)
    # the data packages: the same folder on both, each at its own version (W-208)
    for short in DATA_PACKAGES:
        dd = stage_data(short, stage)
        dv = data_version(short)
        data_tarball(data_manifest(short), dd, npm_out / f"snipelint-data-{short}-{dv}.tgz")
        data_wheel(data_module(short), f"snipelint-data-{short}", pep440(dv), data_description(short), dd, pypi_out, licence=DATA_LICENCES[short])
    # the skills package: the same folder on both, snipe at exactly v (W-77)
    sd = stage_skills(stage)
    data_tarball(skills_npm_manifest(v), sd, npm_out / f"snipelint-skills-{v}.tgz")
    data_wheel(SKILLS_MODULE, SKILLS_PYPI, pep440(v), SKILLS_DESC, sd, pypi_out, requires=(f"snipelint=={pep440(v)}",))
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        list(pool.map(lambda d: npm_pack(d, npm_out), to_pack))

    # PyPI snipelint ×8: maturin's wheels, as built (decision 5)
    engine = sorted(wheels.glob("snipelint-*.whl")) if wheels.is_dir() else []
    for w in engine:
        shutil.copyfile(w, pypi_out / w.name)

    lines = []
    for f in sorted(list(npm_out.iterdir()) + list(pypi_out.iterdir())):
        lines.append(f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.parent.name}/{f.name}")
    (out / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"✔ assembled {len(list(npm_out.iterdir()))} npm tarballs and {len(list(pypi_out.iterdir()))} wheels at {v} in {out}")


# ── check ──────────────────────────────────────────────────────────────────


def tar_files(t: pathlib.Path) -> dict[str, bytes]:
    with tarfile.open(t, "r:gz") as tf:
        return {m.name[len("package/"):]: tf.extractfile(m).read() for m in tf.getmembers() if m.isfile()}


def publish_tiers() -> list[str]:
    """The globs of publish.yml's npm `tier` lines: what a release uploads to npm."""
    wf = (ROOT / ".github" / "workflows" / "publish.yml").read_text(encoding="utf-8")
    return [g for line in re.findall(r"^\s*tier (.+)$", wf, re.M) for g in line.split()]


def check(out: pathlib.Path) -> None:
    v = versionmod.read_version()
    pv = pep440(v)
    bad: list[str] = []

    # npm: exactly the SR-PACKAGES names (B-020), one version, zero dependencies
    npm: dict[str, dict[str, bytes]] = {}
    for t in sorted((out / "npm").glob("*.tgz")):
        files = tar_files(t)
        man = json.loads(files["package.json"])
        npm[man["name"]] = files
        data_short = man["name"][len("@snipelint/data-"):] if man["name"].startswith("@snipelint/data-") else None
        want_v = data_version(data_short) if data_short in DATA_PACKAGES else v
        want_lic = DATA_LICENCES[data_short] if data_short in DATA_PACKAGES else LICENCE
        if man["version"] != want_v:
            bad.append(f"{t.name}: version {man['version']} != {want_v}")
        if man.get("license") != want_lic:
            bad.append(f"{t.name}: license {man.get('license')} != {want_lic}")
        for f in LICENCE_FILES + ("README.md",):
            if f not in files:
                bad.append(f"{t.name}: has no {f}")
        for field in ("dependencies", "peerDependencies", "bundleDependencies", "bundledDependencies"):
            if man["name"] == SKILLS_NPM and field == "dependencies":
                if man.get(field) != {"snipelint": v}:
                    bad.append(f"{t.name}: dependencies {man.get(field)} != {{'snipelint': '{v}'}} — the skills package's one dependency is snipelint at exactly its version (SR-PACKAGES decision 3b)")
            elif field == "dependencies" and man["name"].startswith("@snipelint/rules-") and not man["name"].endswith("-fux-index"):
                short = man["name"][len("@snipelint/rules-"):]
                want = {p: v for p in pack_providers(short)} if short in NPM_PACKS else {}
                if man.get(field, {}) != want:
                    bad.append(f"{t.name}: dependencies {man.get(field)} != {want} — a pack depends only on its own provider, at exactly the release's version (L6 decision 4)")
            elif field == "peerDependencies" and any(man["name"] == n for n, _, _, _ in PROVIDERS.values()):
                want = next(peers for n, _, peers, _ in PROVIDERS.values() if n == man["name"])
                if man.get(field) != want:
                    bad.append(f"{t.name}: peerDependencies {man.get(field)} != {want} (SR-PACKAGES decision 3c)")
            elif man.get(field):
                bad.append(f"{t.name}: has {field} — every package but {SKILLS_NPM}, a pack with a provider and a provider has zero runtime dependencies (L6 decision 4)")
        if man["name"] != "snipelint" and man.get("optionalDependencies"):
            bad.append(f"{t.name}: only snipe may have optionalDependencies")
        if "scripts" in man:
            bad.append(f"{t.name}: has lifecycle scripts")
    want_npm = {"snipelint"} | {f"@snipelint/cli-{k}" for k in TARGETS} | {f"@snipelint/rules-{n}" for n in NPM_PACKS} | {n for n, _ in DEV_PLUGINS.values()} | {SKILLS_NPM} | {n for n, _, _, _ in PROVIDERS.values()} | {f"@snipelint/data-{d}" for d in DATA_PACKAGES}
    bad.extend(sync_dev_core(check=True))
    if set(npm) != want_npm:
        bad.append(f"npm names: missing {sorted(want_npm - set(npm))}, not allowed {sorted(set(npm) - want_npm)}")
    if "snipelint" in npm and npm["snipelint"].get("snipe.schema.json") != SCHEMA.read_bytes():
        bad.append(f"snipe: snipe.schema.json is missing or differs from {SCHEMA.relative_to(ROOT)} (SR-CONFIG decision 6)")
    if "snipelint" in npm:
        opt = json.loads(npm["snipelint"]["package.json"]).get("optionalDependencies", {})
        if opt != {f"@snipelint/cli-{k}": v for k in TARGETS}:
            bad.append(f"snipe optionalDependencies are not exactly the eight binaries at {v}: {opt}")

    # PyPI: snipe ×8 platform wheels and a pure snipelint-rules-* wheel per PyPI pack, nothing else, no sdist
    seen_tags: dict[str, str] = {}
    pypi_packs: dict[str, dict[str, bytes]] = {}
    pypi_skills: dict[str, bytes] | None = None
    pypi_data: dict[str, dict[str, bytes]] = {}
    for w in sorted((out / "pypi").iterdir()):
        m = re.match(r"^(snipelint(?:_rules_[a-z_]+|_data_[a-z_]+|_skills)?)-([^-]+)-([^-]+)-([^-]+)-([^-]+)\.whl$", w.name)
        if not m:
            bad.append(f"pypi: {w.name} is not a wheel snipe publishes")
            continue
        dist, wv, py, abi, plat = m.groups()
        data_short = next((d for d in DATA_PACKAGES if data_module(d) == dist), None)
        want_pv = pep440(data_version(data_short)) if data_short else pv
        want_lic = DATA_LICENCES[data_short] if data_short else LICENCE
        if dist.startswith("snipelint_data_") and not data_short:
            bad.append(f"pypi: {w.name} is not a data package data-packages/ holds")
            continue
        if wv != want_pv:
            bad.append(f"{w.name}: version {wv} != {want_pv}")
        with zipfile.ZipFile(w) as z:
            meta = z.read(f"{dist}-{wv}.dist-info/METADATA").decode()
            names = z.namelist()
            requires = re.findall(r"(?m)^Requires-Dist: *(.*)$", meta)
            if dist == SKILLS_MODULE:
                if requires != [f"snipelint=={pv}"]:
                    bad.append(f"{w.name}: Requires-Dist {requires} != ['snipelint=={pv}'] — snipe at exactly its version (SR-PACKAGES decision 3b)")
            elif requires:
                bad.append(f"{w.name}: has Requires-Dist — zero runtime dependencies")
            if f"License-Expression: {want_lic}" not in meta:
                bad.append(f"{w.name}: METADATA has no License-Expression: {want_lic}")
            for f in LICENCE_FILES:
                if not any(n.endswith(f"/licenses/{f}") for n in names):
                    bad.append(f"{w.name}: has no dist-info/licenses/{f}")
            if dist == "snipelint":
                key = next((k for k, t in TARGETS.items() if re.fullmatch(t[4], plat)), None)
                if key is None:
                    bad.append(f"{w.name}: platform {plat} is not one of the eight")
                    continue
                if key in seen_tags:
                    bad.append(f"{w.name}: a second wheel for {key}")
                seen_tags[key] = w.name
                _, data = wheel_binary(w)
                cli = npm.get(f"@snipelint/cli-{key}", {}).get(exe(key))
                if cli is not None and cli != data:
                    bad.append(f"{w.name}: its binary differs from @snipelint/cli-{key}'s — one binary per platform (L6 decision 2)")
                for f in ("snipe/__init__.py", "snipe/__main__.py", "snipe/py.typed"):
                    if f not in names:
                        bad.append(f"{w.name}: has no {f}")
            elif data_short:
                if (py, abi, plat) != ("py3", "none", "any"):
                    bad.append(f"{w.name}: a data wheel is py3-none-any")
                prefix = f"{dist}/"
                pypi_data[data_short] = {n[len(prefix):]: z.read(n) for n in names if n.startswith(prefix) and not n.endswith("/")}
            elif dist == SKILLS_MODULE:
                if (py, abi, plat) != ("py3", "none", "any"):
                    bad.append(f"{w.name}: the skills wheel is py3-none-any")
                prefix = f"{dist}/"
                pypi_skills = {n[len(prefix):]: z.read(n) for n in names if n.startswith(prefix) and not n.endswith("/")}
            else:
                if (py, abi, plat) != ("py3", "none", "any"):
                    bad.append(f"{w.name}: a pack wheel is py3-none-any")
                short = next((p for p in PYPI_PACKS if pack_module(p) == dist), dist[len("snipelint_rules_"):])
                prefix = f"{dist}/"
                pypi_packs[short] = {n[len(prefix):]: z.read(n) for n in names if n.startswith(prefix) and not n.endswith("/")}
    if sorted(seen_tags) != sorted(TARGETS):
        bad.append(f"PyPI snipe wheels: missing {sorted(set(TARGETS) - set(seen_tags))}")
    if sorted(pypi_packs) != sorted(PYPI_PACKS):
        bad.append(f"PyPI packs: missing {sorted(set(PYPI_PACKS) - set(pypi_packs))}, not allowed {sorted(set(pypi_packs) - set(PYPI_PACKS))}")

    # pack parity: every published copy is packs/<name>/ (+ LICENSE), so a
    # pack on both registries holds the same files on both, byte for byte
    # (L6 decision 11, SR-RULE-PACKS decision 3)
    for name in PACKS:
        src = ROOT / "packs" / name
        tree = {p.relative_to(src).as_posix() for p in src.rglob("*") if p.is_file()}
        copies = {}
        if name in NPM_PACKS:
            copies["npm"] = {k: x for k, x in npm.get(f"@snipelint/rules-{name}", {}).items() if k != "package.json"}
        if name in PYPI_PACKS:
            copies["PyPI"] = pypi_packs.get(name, {})
        for reg, files in copies.items():
            if set(files) - set(LICENCE_FILES) != tree - set(LICENCE_FILES):
                bad.append(f"rules-{name}: the {reg} copy is not packs/{name}/ (+ LICENSE)")
        if len(copies) == 2 and copies["npm"] != copies["PyPI"]:
            a, b = copies["npm"], copies["PyPI"]
            diff = sorted(set(a) ^ set(b)) or sorted(k for k in a if a[k] != b.get(k))
            bad.append(f"rules-{name}: npm and PyPI differ ({len(diff)} files, e.g. {diff[:3]})")

    # data parity (W-208, L6 decision 15): npm and PyPI hold data-packages/<short>/
    # (+ LICENSE) byte for byte, at the table's own version
    if sorted(pypi_data) != sorted(DATA_PACKAGES):
        bad.append(f"PyPI data packages: missing {sorted(set(DATA_PACKAGES) - set(pypi_data))}")
    for short in DATA_PACKAGES:
        src = DATA_SRC / short
        want = {p.relative_to(src).as_posix(): p.read_bytes() for p in src.rglob("*") if p.is_file() and not p.name.startswith(".")}
        for f in LICENCE_FILES:
            want[f] = (ROOT / f).read_bytes()
        copies = {"npm": {k: x for k, x in npm.get(f"@snipelint/data-{short}", {}).items() if k != "package.json"}, "PyPI": pypi_data.get(short, {})}
        for reg, files in copies.items():
            if files != want:
                diff = sorted(set(files) ^ set(want)) or sorted(k for k in files if files[k] != want.get(k))
                bad.append(f"data-{short}: the {reg} copy is not data-packages/{short}/ (+ LICENSE) ({len(diff)} files differ, e.g. {diff[:3]})")

    # skills parity (W-77, L6): npm and PyPI hold templates/agents/ byte for byte,
    # plus the licence, the README and a manifest at this version
    want_skills = {p.relative_to(SKILLS_SRC).as_posix(): p.read_bytes() for p in SKILLS_SRC.rglob("*") if p.is_file() and not p.name.startswith(".")}
    want_skills[SKILLS_MANIFEST] = skills_manifest(v).encode("utf-8")
    want_skills["README.md"] = SKILLS_README.read_bytes()
    for f in LICENCE_FILES:
        want_skills[f] = (ROOT / f).read_bytes()
    skills_copies = {"npm": {k: x for k, x in npm.get(SKILLS_NPM, {}).items() if k != "package.json"}, "PyPI": pypi_skills or {}}
    if pypi_skills is None:
        bad.append(f"PyPI: no {SKILLS_PYPI} wheel")
    for reg, files in skills_copies.items():
        if files != want_skills:
            diff = sorted(set(files) ^ set(want_skills)) or sorted(k for k in files if files[k] != want_skills.get(k))
            bad.append(f"{SKILLS_NPM if reg == 'npm' else SKILLS_PYPI}: the {reg} copy is not templates/agents/ + its manifest at {v} ({len(diff)} files differ, e.g. {diff[:3]})")

    # SHA256SUMS: exactly the files that will be uploaded, each with its digest (W-18)
    sums = out / "SHA256SUMS"
    listed: dict[str, str] = {}
    if not sums.is_file():
        bad.append("SHA256SUMS is missing")
    else:
        for line in sums.read_text(encoding="utf-8").splitlines():
            m = re.fullmatch(r"([0-9a-f]{64})  ((?:npm|pypi)/[^/]+)", line)
            if not m:
                bad.append(f"SHA256SUMS: malformed line {line!r}")
                continue
            listed[m.group(2)] = m.group(1)
    present = {f"{d}/{f.name}" for d in ("npm", "pypi") if (out / d).is_dir() for f in (out / d).iterdir() if f.is_file()}
    if sums.is_file() and set(listed) != present:
        bad.append(f"SHA256SUMS lists {sorted(set(listed) - present)[:3]} not in dist, and omits {sorted(present - set(listed))[:3]}")
    for rel, digest in listed.items():
        f = out / rel
        if f.is_file() and hashlib.sha256(f.read_bytes()).hexdigest() != digest:
            bad.append(f"{rel}: its sha256 is not the one SHA256SUMS lists")

    # every npm tarball is one publish.yml's npm job uploads (W-150: the
    # dev-server plugins were built into every release and uploaded by none)
    tiers = publish_tiers()
    for tgz in sorted((out / "npm").glob("*.tgz")):
        if not any(fnmatch.fnmatchcase(f"./dist/npm/{tgz.name}", g) for g in tiers):
            bad.append(f"{tgz.name}: no `tier` in .github/workflows/publish.yml uploads it (W-150)")

    if bad:
        fail(f"{len(bad)} release check(s) failed:\n  " + "\n  ".join(bad))
    print(f"✔ {len(npm)} npm packages and {len(seen_tags) + len(pypi_packs) + 1} wheels at {v}: only the SR-PACKAGES names, one version, "
          "zero dependencies but the skills package's snipe, licensed, one binary per platform, each pack its folder on every registry it is on, "
          "the skills package templates/agents/ on both, SHA256SUMS true")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("prepare-wheel")
    e = sub.add_parser("extract")
    e.add_argument("wheel", type=pathlib.Path)
    e.add_argument("outdir", type=pathlib.Path)
    a = sub.add_parser("assemble")
    a.add_argument("--bins", type=pathlib.Path, required=True)
    a.add_argument("--wheels", type=pathlib.Path, required=True)
    a.add_argument("--out", type=pathlib.Path, required=True)
    c = sub.add_parser("check")
    c.add_argument("out", type=pathlib.Path)
    sub.add_parser("sync-dev-core")
    s = sub.add_parser("stage-skills")
    s.add_argument("outdir", type=pathlib.Path)
    sub.add_parser("names", help="every name snipe publishes, one `registry name` per line")
    args = ap.parse_args()
    if args.cmd == "prepare-wheel":
        prepare_wheel()
    elif args.cmd == "extract":
        extract(args.wheel, args.outdir)
    elif args.cmd == "assemble":
        assemble(args.bins, args.wheels, args.out)
    elif args.cmd == "check":
        check(args.out)
    elif args.cmd == "sync-dev-core":
        sync_dev_core()
    elif args.cmd == "stage-skills":
        if args.outdir.exists():
            fail(f"{args.outdir} exists; stage-skills writes a new folder")
        args.outdir.mkdir(parents=True)
        d = stage_skills(args.outdir)
        print(f"✔ the skills package at {versionmod.read_version()} in {d} (SNIPE_SKILLS={d} points snipe at it)")
    else:
        for n in ["snipelint", *[f"@snipelint/cli-{k}" for k in TARGETS], *[f"@snipelint/rules-{x}" for x in NPM_PACKS], *[n for n, _ in DEV_PLUGINS.values()], SKILLS_NPM, *[f"@snipelint/data-{d}" for d in DATA_PACKAGES]]:
            print(f"npm {n}")
        for n in ["snipelint", *[f"snipelint-rules-{x}" for x in PYPI_PACKS], SKILLS_PYPI, *[f"snipelint-data-{d}" for d in DATA_PACKAGES]]:
            print(f"pypi {n}")


if __name__ == "__main__":
    main()
