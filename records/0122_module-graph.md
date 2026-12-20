---
type: Standing Record
kind: component
name: SR-MODULE-GRAPH
title: "SR-MODULE-GRAPH (0122) — a deterministic, whole-repo module and symbol graph for cross-file rules"
description: "snipe builds a cached, incremental graph of every module, export, import and reference across a repo or monorepo, so rules can reason across files: unused exports first, then unused files and dependencies, boundaries, cycles and deprecated-symbol usage."
status: accepted
date: 2026-10-18
feature: "cross-file analysis"
owns:
  - crates/snipe-graph
  - fixtures/css-modules
  - crates/snipe-cli/tests/css_modules.rs
  - crates/snipe-cli/tests/tests_for_new_code.rs
  - fixtures/flags
  - crates/snipe-cli/tests/flags.rs
laws: [L0, L2, L3, L4, L5, L6]
timestamp: 2026-11-24T12:00:00Z
content_sha: ""
---


# SR-MODULE-GRAPH — a deterministic, whole-repo module and symbol graph for cross-file rules

## §1 — For humans

**One of several graphs.** [SR-PROJECT-GRAPH](0103_project-graph.md) is the overview of every graph snipe builds; this record is the one that links modules across a repo. The per-file semantic model it reads is [SR-SEMANTIC-MODEL](0123_semantic-model.md).

**The problem.** Every rule so far looks at one file at a time. "This exported function is used nowhere in the repo" can't be answered from one file: it needs every file, every package in a monorepo, and how imports resolve between them.

**The decision.** snipe builds a **project graph** in three steps:
1. **Facts:** read each file once and record what it declares, exports, imports and references. This is cached by the file's content.
2. **Links:** resolve every import to the module it points at, across workspaces and packages.
3. **Queries:** expose the result to rules that declare `scope: project`.

It is built from the files alone, sorted and offline ([L5](0007_LAW-5-no-model-in-the-engine.md)), and it covers JS/TS, Python and the manifest files ([L3](0005_LAW-3-languages.md)).

**First use case: unused exports.** An exported function that nothing outside its own file imports, and that isn't part of the package's public API, gets reported with a fix.

**The same graph powers the "more like this" rules:**

| Rule (future) | Graph question |
|---|---|
| `graph/no-unused-exports` | Exported, but no reference from any other module and not reachable from an entry point |
| `graph/no-unused-files` | A module nothing imports and no entry point reaches |
| `graph/no-unused-dependencies` | Declared in `package.json` / `pyproject.toml`, never imported |
| `graph/no-undeclared-dependencies` | Imported, but not declared in that package's manifest (common monorepo bug) |
| `graph/no-deep-imports` | Package A imports `@acme/b/src/internal/x` instead of B's public entry |
| `graph/boundaries` | `packages/ui` must not import `packages/server`; `domain` must not import `infra` (layer rules) |
| `graph/no-cycles` | Circular imports between modules or packages |
| `graph/no-unused-css-classes` | A class defined in CSS that no HTML `class`, JSX `className` or TSX template references |
| `graph/no-deprecated-usage` | Any reference to a deprecated symbol (see [SR-BASELINE](0104_baseline-and-deprecations.md)) |
| `graph/untested-function` | A new or edited function that no test file reaches (decision 9) |
| `graph/function-coverage` | A new or edited function an lcov report shows under `min` (decision 9) |

**Prior art:**
- **Knip** (JS/TS): unused files, exports, types and dependencies, with workspaces, entry points and framework plugins.
- **Vulture** (Python): dead code, with confidence levels and whitelists.
- **import-linter** (Python): layer and forbidden-import contracts.
- **dependency-cruiser** (JS): boundaries and cycles.

snipe folds all of these into one engine, one graph and one rule format.

```mermaid
flowchart LR
    F["files"] --> X["facts per file<br/>(cached by content)"]
    X --> K["link: resolve imports<br/>across workspaces"]
    K --> G["project graph"]
    G --> R["scope: project rules"]
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   files --> facts (cached) --> link imports across packages --> graph --> project rules
```

</details>

---

## §2 — For agents

### Context

Every rule so far reads one file at a time. Unused exports, unused dependencies, boundaries, cycles and deprecated-symbol usage all need the whole repo, across every package in a monorepo.

### Decision


#### 1. What the graph holds

| Node | From |
|---|---|
| **Workspace / package** | `package.json` `workspaces`, `pnpm-workspace.yaml`; `[tool.uv.workspace]`; any folder with its own `package.json` or `pyproject.toml` under the configured roots |
| **Module** | Each JS/TS/Python file; Markdown files as link targets; a CSS Module stylesheet with its local classes (decision 8) |
| **Symbol** | Each top-level declaration: function, class, const/let, type, interface, enum, and Python module-level def/class/assignment |

| Edge | Meaning |
|---|---|
| `exports` | module → symbol (including `export … from` re-exports, `export *`, and Python `__all__`) |
| `imports` | module → symbol or module (named, default, namespace, side-effect, dynamic) |
| `references` | symbol → symbol (an identifier inside one declaration that resolves to another) |
| `declares-dependency` | package → external package (from the manifests) |
| `links` | Markdown → file (relative links); HTML → file (`<script src>`, `<link href>`, `<img src>`) |
| `uses-class` | HTML / JSX / TSX → CSS class selector |
| `reads-class` | JS / TS → a class of the CSS Module it imports: `styles.x`, `styles["x"]`, `{ x } = styles`, `import { x }` (decision 8) |

#### 2. Resolution, without a type checker

- **JS/TS** follows Node and bundler resolution:
  - relative paths and extension probing;
  - `package.json` `exports`, `main`, `module` and `types`;
  - tsconfig `paths`, `baseUrl` and project references.

  Workspace package names resolve to the **local source**, not `node_modules`. The resolver is `snipe-graph`'s own and works over the project's file set without reading the disk, so the graph stays a pure function of the files and a rule test's virtual repo resolves exactly as a checkout does; `oxc_resolver` (Rust, MIT) was the planned choice and is not a dependency, because it reads the disk.
- **Python** resolves:
  - package roots (detects `src/` layouts);
  - `__init__.py` and namespace packages;
  - relative imports;
  - `from x import *` through `__all__`.
- **Namespace imports** (`import * as ns`, `import mod`): `ns.x` counts as a use of `x`. If `ns` itself is passed around, every member counts as used, which is the conservative choice.
- **Module augmentation** (`declare module "./x" { interface I { … } }`) merges into `./x`'s `I`, so it counts as a use of `I`, like a type-only import.
- **A stylesheet linked from HTML** (`<link href>`) is imported by that page, not an entry: its classes are still checked by `graph/no-unused-css-classes`.
- **Out of scope for v1:** class members and methods. `obj.method()` can't be resolved without types. Only top-level symbols are tracked.

#### 3. Entry points: things used from outside the repo

A symbol reachable from an entry point is **never** unused:

| Source | Entry points |
|---|---|
| `package.json` | `main`, `module`, `exports`, `types`, `bin`; a package not marked `"private": true` keeps its whole public export surface |
| `pyproject.toml` | `[project.scripts]`, `[project.entry-points]`, `__main__.py` |
| Framework presets | Next.js routes, Stencil `@Component` classes, Storybook stories, Jest/Vitest test files, `*.config.*` files, pytest and unittest tests (`test*.py`, so Django's `tests.py`; `*_test.py`) and `conftest.py` |
| Decorator registration | Functions decorated with configured registrars (`app.get`, `router.post`, `pytest.fixture`, `click.command`, Flask's request, error and template hooks such as `bp.before_app_request`, Django's template library `register.filter` / `simple_tag` / `inclusion_tag` / `tag`, …) count as used |
| Config | `[graph] entry = ["scripts/**/*.ts"]` |

#### 4. Dynamic code is reported honestly, never guessed

- **Explicit keep:**
  - `/** @public */` or `/** @keep */` (JSDoc);
  - `# snipe: keep` (Python);
  - `[graph] keep = ["src/plugins/**"]` in config.
- **Dynamic access marks a module `dynamic`:**
  - a dynamic `import()` with a template string marks every module matching its pattern as reachable;
  - Python `importlib.import_module(var)` or `getattr(module, name)` marks that module `dynamic`.
- **Certainty is part of the result.** Exports of a `dynamic` module are reported as `info` with `certainty: uncertain`, never as errors. This is the deterministic version of Vulture's confidence levels: the reason is stated, not scored.

#### 5. Cached and incremental

- Per-file facts are cached in `.snipe/cache/` (gitignored), keyed by content hash plus snipe version.
- **Full run:** extract only changed files, then relink. Linking is cheap compared with parsing.
- **Hook mode** (an agent edited one file):
  1. Re-extract that file.
  2. Relink only its edges.
  3. Report project rules for the symbols the file declares, plus a note for symbols the edit just left unused.

  Target: under 300 ms on a 10,000-file repo with a warm cache.
- **Measured (W-168, 2026-11-07; a release build on the decider's loaded Mac; [results](../experiments/graph-scale/RESULTS.md)):** the hook target is **not met** — `snipe hook <file>` on the 10k graph workload (`snipe bench --graph`) takes 2.0 s median, 4.5 s p95, because hook mode is not built as written: every hook re-reads every file, looks up every file's facts, relinks the whole graph and runs every project rule. Full `check` with `js/project` and `py/project`: 6.3 s cold and 2.3 s warm at 10k, 56 s and 14 s at 100k, 1,186 s and 955 s at 1M; peak memory about 6 KiB a file (6.1 GiB at 1M). Past ~200k files the default `[cache] max_size` ([SR-CACHE](0109_cache.md) decision 6, 512 MB) prunes facts a warm run needs, so warm runs re-extract. Each stage is reported apart by `--timings` ([SR-CLI-MCP](0115_cli-and-mcp.md) decision 2). No budget is set; the decider rules which sizes get one ([L8](0010_LAW-8-performance-budgets.md)).
- **Determinism ([L5](0007_LAW-5-no-model-in-the-engine.md)):** the graph is a pure function of the files and config. A cache hit and a cold build must give identical results; a test enforces this.

#### 6. How a project rule is written

Same Markdown format, same [L4](0006_LAW-4-every-rule-has-a-fix.md) fix contract. The `snipe` block uses `scope: project` and a `graph:` query instead of a syntax pattern.

````markdown
---
id: graph/no-unused-exports
title: Exported symbols must be used somewhere
languages: [javascript, jsx, typescript, tsx, python]
severity: error
fix: suggest
fix_reason: "Static analysis can't rule out reflective or external use, so removal needs a human or agent to accept the diff."
---

Every exported symbol must be imported by another module, be reachable
from an entry point, or be marked `@public` / `# snipe: keep`.

```snipe
scope: project
graph:
  symbol:
    exported: true
    kind: [function, class, variable, type, interface, enum]
  unless:
    - reachable_from: entry
    - tagged: [public, keep]
  when:
    external_references: 0
message: "`$SYMBOL` is exported but never used outside `$FILE`"
certainty_from: module.dynamic
fix:
  - when: { local_references: ">0" }
    do: [strip-export-keyword]       # still used in its own file: just un-export it
  - else:
    do: [remove-declaration]         # unused everywhere: delete it
```

### Examples
#### TypeScript
#### Don't
```ts files
// packages/utils/src/date.ts
export function formatDate(d: Date) { return d.toISOString(); }
export function parseDate(s: string) { return new Date(s); }
// packages/web/src/app.ts
import { formatDate } from "@acme/utils";
console.log(formatDate(new Date()));
```
#### Do
```ts files
// packages/utils/src/date.ts
export function formatDate(d: Date) { return d.toISOString(); }
// packages/web/src/app.ts
import { formatDate } from "@acme/utils";
console.log(formatDate(new Date()));
```
````

- **Import queries:** `graph: import: { form: [import, export, dynamic, require], resolves | declared | published: false }` reports import specifiers rather than symbols; it backs the six `node/no-{missing,extraneous,unpublished}-{import,require}` rules (W-11). The graph never reads `node_modules`: `resolves: false` judges only the project's own paths (relative, absolute, tsconfig `paths`) that are extensionless or JavaScript/TypeScript; `declared: false` reads the nearest `package.json`, and a type-only import is satisfied by its `@types/` package; `published: false` applies only to a package that is not `private` and lists `files`.
- **Queries on what another module exports (W-175, 2026-11-08).** Seven `import:` checks read an import against the module it names, one `cycle:`, one `export:` and one `module:` check read the linked modules, so the eslint-plugin-import / import-x rows that ask about another file's contents are project rules, not natives (a native sees one file). Each is a `graph:` block of the same shape as above and none adds a fact the graph did not already hold but one: `FileFacts::default_name`, the name a module's default export goes by in its own file (a function or class declaration's name, the identifier exported, the first argument of the call it wraps, the local of `export { x as default }`; `FACTS_VERSION` 7).

  | block | reports | fix |
  |---|---|---|
  | `import: { names: unexported }` | `import { x } from "./m"` and `export { x } from "./m"` where `./m` exports no `x` | `nearest-export` (`suggest`): the one export within two edits, the local name kept (`{ near as x }`); none near, no fix |
  | `import: { default: missing }` | a default import of a module with no default export (`export *` does not pass `default` on) | none |
  | `import: { namespace: unexported }` | `ns.x`, `ns["x"]` and `const { x } = ns` where the module exports no `x`; `import * as ns` of a module that exports nothing | `nearest-export` for a plain `ns.x` |
  | `import: { default_name: named }` | `import x from "./m"` where `./m` also exports `x` by name — unless both exports are one binding (`export { x }` beside `export default x`) | none |
  | `import: { default_member: named }` | `x.y` and `const { y } = x` off a default import `x`, where `./m` also exports `y` by name | none |
  | `import: { default_name: differs }` | a default import (or `{ default as x }`) bound to another name than the default export's own (`default_name`) | none |
  | `import: { deprecated: jsdoc }` | an import, and each use of it, of an export whose declaration carries a JSDoc `@deprecated` (through re-exports), and `ns.x` of a deprecated `x`; the note is the message | none |
  | `import: { visibility: restricted }` | a named, default or namespace-member import of an export whose declaration carries a JSDoc `@private` (importable from the module's own folder only) or `@package` (its folder and the folders under it), found through re-exports (W-199); an import written in an `index` file, a dynamic `import()`, a `require()`, a type-only import and a tag that is only a prefix (`@packageDocumentation`) are not judged. `FACTS_VERSION` 9 adds the tags to `Decl::tags` | none |
  | `cycle: { form: [import, export, dynamic] }` | each import whose target reaches the importing module again through imports (strongly connected components, the shortest way back named); `import type` and an import whose every specifier is a type close no cycle | none |
  | `export: { star: conflicts }` | a name two `export *` of one module bring in, or an `export *` and a named export of that module both do (types and values of one name are two exports); an `export *` of a module with no named export | none |
  | `module: { exports: [missing, unused] }` | a module with no export at all; a named or default export no other module imports, `export *` passing the names of a module that is itself read | `strip-export-keyword` / `remove-declaration`, as `graph/no-unused-exports` |

  - **What stays silent, so a finding is never a guess:** a target that is not an ES module (CommonJS, a script — no `import`/`export` statement at all), is TypeScript `export =`, or has an `export *` the graph cannot read (an external package, an unresolved path) — `names`, `default`, `namespace` and `default_member` judge only a module whose export names are all known; a namespace that is passed around whole (`members` is `None`); a type-only import.
  - **Not built, and said on each rule's page:** a computed namespace access (`ns[x]`) and an assignment to a member of a namespace (upstream's `allowComputed` and "Assignment to member"), a namespace reached two levels deep (`ns.a.b`), a module-level `@deprecated`, and `ignoreExports`/`src` of `import/no-unused-modules` (the entry points, `[graph] keep` and the package's public surface decide what is read from outside).
  - **Cost ([L8](0010_LAW-8-performance-budgets.md)):** the graph is built when a project rule is on (decision 5); these checks run only for a rule that names them, once per run, over modules already linked (export names memoised per module, SCC one linear pass). The only fact added is read for a module that has a default export, from the statement already visited by `exports()`; `extract` of an 800-statement file does not move beyond the run-to-run noise (3.3–6.2 s for 50 runs with it, 3.3–3.9 s without, a debug build on a loaded Mac), and `FACTS_VERSION` 7 makes each cache entry be read once more. Because every one of these rules builds the graph, none is in `js/recommended`: `check_cold_10k` pays for the graph only for a repo that opts in (`js/project`).

- **Files outside `[files]` or `languages`** are still read for their uses, so an export they import is not reported; findings are reported only in files the config lets be checked.
- **Multi-file examples** use a `files` fence: one block holding several `// path` sections. `snipe test` builds a small virtual repo from it.
- **Debugging:**
  - `snipe graph refs @acme/utils#parseDate` lists every reference and the entry points it can reach;
  - `snipe graph why-unused <symbol>` shows each `unless` clause and why it failed. This is the project-rule equivalent of `match --explain`.

#### 7. Output

```
$ snipe check --rule graph/no-unused-exports
packages/utils/src/date.ts:2:1  error  graph/no-unused-exports  `parseDate` is exported but never used outside `date.ts`  [suggest]
packages/legacy/src/plugins.py:14:1  info  graph/no-unused-exports  `register` looks unused (module uses importlib — uncertain)  [suggest]

1 error, 1 info · 2 suggestions (`snipe fix --unsafe` or review with `--dry-run`)
```

#### 8. Stylesheet modules (CSS Modules)

*Ruled by Arpit, 2026-10-26 (W-63): "The CSS pack should work with SCSS, and CSS modules as well", and "Create separate packages for SCSS and CSS modules".*

- **A CSS Module** is a `.css` or `.scss` file named `*.module.css` or `*.module.scss`, or matching `[css] modules` (globs from the project root; root config only). Facts are read for every stylesheet from its text — not from a tree, because tree-sitter-scss cannot read all modern Sass and a class it missed would be reported as undefined — and the graph decides by name and config whether the file is a module.
- **What a module holds:** its local classes (`:global(.x)` and a bare `:global` switch leave scope, `:local` returns; `&-suffix` is named from a parent that is one plain class; classes inside `@keyframes`, comments, strings and `url()` are not classes), each `composes: a b [from "./f.module.css" | global]`, and what it exports to JavaScript, the `:export` keys and the `@value` names.
- **What reads it:** an import of a module stylesheet binds its classes as members: `styles.x`, `styles["x"]`, `const { x, y: z } = styles` and `import { x } from "./a.module.css"`. A `composes: a from "./b.module.css"` is a read of `b`'s `.a`, and `composes: a` one of this file's.
- **Two queries,** `graph: { module: { classes: unused } }` (reported in the stylesheet, at the class; fix `remove-rule` when the class is its rule's only selector) and `graph: { module: { classes: undefined } }` (reported in the JS or TS file, at the name). They back `css-modules/no-unused-class` and `css-modules/no-undefined-class`.
- **Never a guess.** A module read by a computed name (`styles[name]`, a template), spread, rest-destructured or passed to a function is *dynamic*: `no-unused-class` reports nothing for it. A module no file imports is unjudged. A module whose class names could not be worked out (interpolated selector, `&-suffix` on a selector list) is *incomplete*: neither query judges it.
- **The bundler's names.** `[css] modules_convention` is css-loader's `localsConvention` (`asIs`, `camelCase`, `camelCaseOnly`, `dashes`, `dashesOnly`): `.btn-primary` is `styles["btn-primary"]` under `asIs` and also `styles.btnPrimary` under `camelCase`; both queries compare through it.
- **Per-file rules** (`css-modules/composes-valid`, `class-naming`, `no-global`) are `native:` rules of the `css-modules` pack; `composes-valid` reads the file a `composes` points at through the project view ([SR-ARCHITECTURE](0108_architecture.md) decision 15b). The `css/*` rules read a module stylesheet in a *module mode* and report none of its syntax (`@value`, `composes`, `:export`, `:import()`, `:global`, `:local`).
- **Not built:** the graph does not follow `composes` through an `@import`, a `@value … from` is read as an export only, and a module imported only from HTML or a template is unjudged.


#### 8a. Global stylesheets and what loads with them (W-199)

*Three Biome rows that need a view across files — `noUndeclaredClasses`, `noUnusedClasses`, `noUndeclaredCustomProperties` — as `graph: { sheets: … }` queries (`crates/snipe-graph/src/sheets.rs`).*

- **What loads with a file.** The graph's own edges, read from what the project's files say: a JS or TS module specifier (`import "./x.css"`, `require`, `import()`), an HTML `<script src>` and `<link href>`, a stylesheet's `@import`, `@use` and `@forward` (Sass spellings: no extension, `_partial`, `index`). A file's **scope** is what each of its *entries* reaches — the files nobody loads that reach it through those edges (an app's `main.jsx`, a page; the file itself when nobody loads it) and everything they load. So a global `index.css` imported by `main.jsx` is in the scope of every component under it. A CSS Module (decision 8) is not a global stylesheet and is left out of all three queries.
- **What is read.** Each stylesheet's classes (decision 8's scan, the same text read, `incomplete` included), its custom properties (`--x: …` and `@property --x`) and its `var(--x …)` reads with whether a fallback is given (`SheetFacts`, `FileFacts::sheet`); each JS file's static JSX `className` / `class` words (`FileFacts::class_uses`: a string, `{"…"}`, a template with no interpolation; only a word of letters, digits, `-` and `_`, so `md:w-1/2` is no class); every `--name` a script or page writes (`FileFacts::props_set`: it may set a property at run time). `FACTS_VERSION` 9.
- **Three queries.** `sheets: { classes: undeclared }` — a class a script writes that no global stylesheet of its scope declares (reported in the script, at the word; `js/no-undeclared-classes`); `sheets: { classes: unused }` — a class a global stylesheet declares that no JS or HTML file whose scope holds the stylesheet writes, by the words every file holds (strings, attribute values, the static start of a built name, `@apply` / `composes` in the stylesheets of the scope), fix `remove-rule` as `graph/no-unused-css-classes` (reported in the stylesheet; `css/no-unused-classes`); `sheets: { properties: undeclared }` — a `var(--x)` without a fallback that no stylesheet of the scope declares and no script or page of it writes (reported in the stylesheet, at the name; `css/no-undeclared-custom-properties`).
- **Never a guess.** A scope that holds anything the graph cannot read is *unreadable* and the queries are silent for it: a stylesheet of a package or another host (an `@import` that is not a project file, `@import url(https://…)`), a Sass partial that is not found, Tailwind's directives (`@tailwind`, `@plugin`, `@theme`, `@source`, `@config`, `@utility`), a stylesheet whose class names or property names are interpolated, a JS specifier that names a stylesheet and resolves to none (`import "bootstrap/dist/css/bootstrap.css"`), an HTML page with an inline `<style>` or a `<link>` of another host. A file no stylesheet loads with, and a stylesheet no file loads (`classes: unused`, `properties: undeclared`), are unjudged.
- **Not built.** An HTML `class` attribute as the place of a finding (the `html` pack has no rule that reads a graph); a class used only in a JSX `style` string or a property in one; classes added by `classList`, a library or a template engine are seen only as words (they keep a class, they do not declare one); a stylesheet reached through a bundler alias or `~package`; the order or specificity of the cascade.
- **Cost ([L8](0010_LAW-8-performance-budgets.md)).** Built only for a rule that names a `sheets:` query, which no preset in a `recommended` turns on (`js/project` and `css/project` do); the edges are one pass over the modules, every file's entries (the files nobody loads that reach it) come from one pass down the load graph and a scope is built once per distinct set of entries, not once per file. **The first form walked every ancestor and unioned every entry's closure per file — cubic on a project of barrels: the `perf graph` group ran past its 20-minute limit in `ci` from 2026-11-24 (it took 100 s before W-199); measured on the graph workload, debug build, `graph-rules` at 1,000 / 2,000 / 10,000 files was 6.4 s / 55 s / did not finish, and is now 0.28 s / 0.70 s / 8.2 s, the findings unchanged (corpus css 82,297 and js 15,775 findings, 0 failed).** A rule that asks a per-file question of the project graph is run on the graph workload (`snipe bench --graph`) before it lands. The facts add one scan of each stylesheet and a walk of each JS file's JSX attributes, and make each cache entry be read once more (`FACTS_VERSION` 9).


#### 9. Tests for new code: `graph/untested-function` and `graph/function-coverage`

*Ruled by Arpit, 2026-10-26 (W-71): "if a new function is added … it should have a unit test for it. And by default, it should have a coverage of around 60%, which can be configured … for JS, TS, Python. But if there are older functions, then no need … If somebody is editing that function, then this rule again gets applied." Scope: "every function unless called out in a separate `.snipeignore` file"; coverage per function; diff-scoped, confirmed "yes".*

- **Diff-scoped.** Only the change set's **new and edited** functions are judged ([SR-BASELINE](0104_baseline-and-deprecations.md) decision 3 says how a function is new, edited or untouched, by token stream). An untouched function is never reported, whatever its coverage. With no change set (plain `check`, no git, a shallow clone) nothing is judged and the header says `new code: no change set; test rules not evaluated`.
- **What counts as a function** is `snipe_lang::functions`: declarations, methods (getters and setters included), arrow and function expressions bound to a name (a `const`, a class field, an object property), Python `def` and `async def` at module or class level. Not: anonymous callbacks, nested functions (judged through the one that holds them), overload signatures, abstract methods, `.d.ts` files, and **test files** — the graph's test presets: Jest/Vitest `*.test.*` and `*.spec.*`, a file under `__tests__/`, pytest/unittest `test*.py`, `*_test.py`, `conftest.py` (`snipe_graph::is_test_file`).
- **`graph/untested-function`** (`error`, `manual`): a new or edited function that **no test file reaches**. A test reaches it by graph identity — imported under any alias, through a barrel or a renamed re-export (`export { a as b } from`), as `from pkg.mod import f` or `mod.f`; a method is reached when its class is. A function its module does not export is reached when a test file imports the module. A test that takes the whole module (`import *` passed around, `from m import *`) reaches every name in it. **Strings are not identity:** `mock.patch("pkg.mod.f")` does not reach `f`. The finding sits on the function's first line, so a `snipe-ignore` above it covers it: "`computeTax` is new and no test reaches it (add one in `orders.test.ts`, or exempt it in `.snipeignore`)". It needs no report, so it also runs in the pre-commit hook and the agent hook.
- **`graph/function-coverage`** (`error`, `manual`): a new or edited function whose line coverage in an **lcov** report is under `min`. Of the report's `DA` lines inside the function's span *as snipe parses it now*, the share with hits above 0 — the tool's own `FN` records are not trusted, so Jest, Vitest, c8, coverage.py and pytest-cov are judged alike. "`computeTax` is 42% covered (5 of 12 lines; min 60)", with `data: { function, change, covered, lines, pct, min }`. A function with no instrumented line is skipped. snipe reads lcov itself ([L11](0013_LAW-11-dependencies.md)); a `SF:` path may be absolute or relative to the report's folder or the project root. Only lcov is read; Istanbul's and coverage.py's JSON, and Cobertura XML, are not.
- **The engine never runs tests** ([L5](0007_LAW-5-no-model-in-the-engine.md)): the report is an input, `--coverage <path>` or `[coverage] report` (relative to the config file; the flag wins). No report: not evaluated, and the header says `coverage: none; not evaluated` — unless `[coverage] require_report` is `true`, which makes it one error at the config file.
- **`snipe/stale-coverage`** (`warn`, `manual`): the report does not name a judged file, has a `DA` line past its end, or counts a line that is blank or a comment now. One finding at the file's first line, and no coverage verdict for that file. lcov carries no content hash, so a stale report is only mostly caught: generate it in the same CI job, before `snipe check`.
- **Options, in `[coverage]`** (root config only; the rules' severities stay in `[rules]`): `[coverage] scope` — `all` (default, Arpit's ruling) or `public` (exported in JS/TS; no leading `_` or in `__all__` in Python); `[coverage] min` — 0–100, default `60`; `[coverage] mode` — `function` (default) or `patch`, one finding when all judged functions' lines together are under `min` (diff-cover's measure); `[coverage] require_report` — default `false`; `[coverage] on_no_change_set` — `skip` (default) or `all`, every function judged, for a baseline roll-out; `[coverage] ignore_names` — a regex of function names never judged; `[coverage] report`; and `[coverage] ignore`, the old spelling of `[snipeignore]`, which is [SR-BASELINE](0104_baseline-and-deprecations.md) decision 12's.
- **Exemptions:** `.snipeignore` lines naming these rules ([SR-BASELINE](0104_baseline-and-deprecations.md) decision 12; a line naming no rule means both, until the next minor release) and the inline `snipe-ignore`.
- **Opt-in** ([L8](0010_LAW-8-performance-budgets.md)): `extends = ["snipe:tests"]` — the engine's own preset, not in any `recommended` ([SR-RULE-PACKS](0101_rule-packs.md) decision 3) — or a `[coverage]` table, or a rule named in `[rules]` (which turns on that one). Off, no graph is built for them and nothing here runs.
- **The header** (`text` and `agent`, and `new_code` in JSON): `new code: 3 new, 1 edited functions since <base>` and, when the coverage rule runs, `coverage: <report> (N files)` ([SR-CLI-MCP](0115_cli-and-mcp.md)).
- **The test:** `crates/snipe-cli/tests/tests_for_new_code.rs` on real git repos — JS/TS with a renamed barrel re-export and an unexported helper, Python with a class, an alias and a `mock.patch` string, `--changed-since`, `--staged`, the agent hook, no change set and `on_no_change_set = "all"`, lcov with absolute and relative `SF:`, `min`, `mode = "patch"`, `require_report`, three kinds of stale report; and `crates/snipe-graph/src/tests.rs` for what a test reaches.

#### 10. Words across the project: `graph: { terms: inconsistent }`

*W-103, 2026-10-28: SR-SPELL's `spell/inconsistent-term` needs every file's words at once, so it is a project rule; the decider ruled the rule and its fix class in SR-SPELL decision 5.*

- **The query:** `graph: { terms: inconsistent }`, with `fix: { do: [respell] }` — the primitive only this query takes, and the only one it takes. `snipe_graph::run` gives it nothing: like `graph/no-deprecated-usage`, the engine runs it (`crates/snipe-engine/src/project.rs`), because its words are the spell pack's data, not the graph's facts.
- **What it reads:** while the rule is on, the project stage's sources carry the text of every file in its languages, the files `[files]` or `languages` leave out included, so they count; findings are reported only in files `check` would check, after `snipe-ignore`, as for every project rule.
- **Cached and incremental (decision 5):** a file's words are read once, through `snipe_native::spell::term_uses`, and cached by its text, its language, the grammars and the rule set's fingerprint (which covers every pack's data table); a watch re-reads a saved file's and runs the rule over every file again.

#### 11. Feature-flag expiry: `graph: { flags: reads | markers | registry }`

*Asked by Arpit, 2026-10-29 (Cowork, voice; W-130): "We need to build it out for all of them … in a bit more generic way, because … people might be using wrapper over Unleash, wrapper over LaunchDarkly or Split.io"; on where a flag's expiry lives, registry or inline: "Both." The design is [the proposal](../work/proposals/deps-flags-markers-reviews.md) §3; what it left open is decided here.*

- **Accessors are config** — `[flags] accessors`: a call pattern with one `$NAME` slot. Its arguments are `$NAME`, `$_` (any one), `$$$` (any number, last), `{ key: $NAME }` (a JS object literal's key) or `key=$NAME` (a Python keyword); `$_.` before a dotted callee matches any receiver (`$_.variation($NAME, $$$)` matches `ldClient.variation(…)` and `useLDClient().variation(…)`). A pattern with an object key is JS/TS only, one with a keyword Python only, the rest both. A pattern that does not parse, or names no `$NAME` or two, is a config error at load.
- **Presets** — `[flags] presets`: the same patterns shipped, `launchdarkly`, `unleash`, `split`, `openfeature`, `growthbook`, `flagsmith`, for JS/TS (React hooks included) and Python, in `crates/snipe-graph/src/flags/patterns.rs`. Each is its SDK's documented read of **one flag by its key**; a read of every flag at once (`useFlags()`, `allFlags()`) names no flag and is not a pattern. Split's server SDK takes the user key first (`getTreatment(key, flag)`), its browser SDK not (`getTreatment(flag)`): both are patterns, by arity.
- **Wrappers, found** (the accessor flow): a named function whose own parameter flows **unchanged** — never reassigned in it — into the `$NAME` slot of an accessor is an accessor too, and so, to a fixpoint, is a function that does the same to that one: a wrapper of a wrapper, across files. A top-level function is followed through the graph's import resolution (decisions 2 and 3): a named, default, aliased or namespace import, a barrel re-export, a Python `from m import f` or `import m` and `m.f`, a submodule import. A class method or an object literal's function property (`self` dropped in Python) is called as `$_.name(…)`, and counts only in its own file and the files that import that file — so a wrapper method named `get` does not make every `map.get("x")` of the project a flag read. Deterministic: the files, functions and calls are visited in path order, and the fixpoint is bounded by the number of functions. `snipe flags accessors` ([SR-CLI-MCP](0115_cli-and-mcp.md) decision 1) prints every pattern and wrapper with where it comes from.
- **Names:** a string literal, or a template string with nothing interpolated; a constant, an enum member (TS `enum`, a Python `Enum` class attribute, `.value` or not) or an object literal's key, declared at a module's top level, in the file or imported from another through the graph. Anything else — a parameter no wrapper explains, an f-string, a concatenation, a call — is **dynamic**: one `info` finding marked uncertain (decision 4), never an error.
- **The registry**, `.snipe/flags.toml` (relative to the project root): `[[flag]]` tables with `name`, `owner`, `ticket`, `expires` (a `YYYY-MM-DD` date, quoted or a TOML date, or `"never"`, which needs `reason`), `keep` (`"on"` or `"off"`: the flag is decided) and `reason`. Another key is an error. **Inline markers**: a comment whose text starts `snipe-flag <name>`, then `expires`, `owner`, `ticket`, `keep` and `reason` (the rest of the line), each a word; `expires` is required. With **`[flags] inline`** = `"allow"` (the default) a marker registers its flag when the registry does not; the registry wins when both do, and the marker is rewritten to match (auto). One flag marked in several places with different values is an error at each, with no edit: moving it into the registry is a person's choice of the values. `"registry-only"` makes every marker an error; one whose flag the registry has is removed (auto).
- **At each read** (`js/flag-expiry`, `py/flag-expiry`; `suggest`): not registered → `error`; within **`[flags] warn_days`** (default 14; an integer or `"14d"`, `"2w"`) before its `expires` on the as-of date → `warn`; past it → `error`; decided (`keep`) → `warn` whatever the date; `"never"` with a `reason` → nothing; a dynamic name → `info`, uncertain. **Each finding's severity is its own** (the rule's severity in `[rules]` turns it on or off), as `[deps]`'s grades are (SR-RULE-PACKS decision 15). Dates are judged on the as-of date only ([SR-BASELINE](0104_baseline-and-deprecations.md) decision 4: `--as-of`, `SNIPE_AS_OF`, `HEAD`'s commit date), never the clock; with none, only unregistered, decided and dynamic reads are reported. **No flag service is ever asked** ([L5](0007_LAW-5-no-model-in-the-engine.md)): the registry is the truth.
- **The fix, `keep-branch`** (`suggest`): with `keep = "on"` or `"off"`, a read that is the **whole condition** of an `if` or a conditional expression (`?:`, `a if c else b`), with arguments that have no side effect (literals, names, member paths, objects of them), keeps that branch: the block's statements re-indented in place of the `if` (Python: dedented; an `elif` becomes the `if`; an emptied block gets `pass`), the `else` branch or nothing for `"off"`. Refused, so the finding is `manual`: a read inside a larger condition (`&&`, `!`, `await`), an argument with a side effect, a JS block that declares a name (it would leak into the enclosing scope), an `if` that does not start its line. Without `keep` the fix is `manual`: the rule's steps, carried by the default `snipe-fix` skill ([L4](0006_LAW-4-every-rule-has-a-fix.md) decision 10).
- **At each marker** (`js/flag-marker`, `py/flag-marker`; `auto`, fix `fix-marker`): disagrees with the registry → `warn`, rewritten; a marker that cannot be read, has no `expires`, `never` without a `reason`, or conflicts with another → `error`, by hand; its flag has no read left → `info`, removed (the comment, and its line when alone on it).
- **In the registry** (`data/flag-registry`; `auto`, fix `remove-entry`): an entry no read names → `info`, removed (the `[[flag]]` table to the next header; the last one with the blank lines before it); while any read is dynamic the verdict is uncertain and the entry stays. No `name`, an unknown key, a name twice, a bad `expires` or `keep`, `never` without a `reason`, or a file that is not TOML → `error`, by hand. A `snipe fix --unsafe` that collapses a flag's last read removes its entry in the same run.
- **Opt-in** ([L8](0010_LAW-8-performance-budgets.md)): a **`[flags]`** table in the root config turns the five rules on in whichever of the `js`, `python` and `data` packs the project loads (as `[coverage]` turns on decision 9's rules), each still `preview` while it is; `"<id>" = "off"` in `[rules]` turns one off; naming one in `[rules]` turns it on. They are in no preset. With no `presets` and no `accessors`, nothing is read.
- **How it runs:** the engine runs the three queries (`crates/snipe-engine/src/flags.rs`; `snipe_graph::run` gives them nothing), once per run for all five rules: each JS, TS and Python file's flag facts — its calls and their arguments, its functions and parameters, its string constants, its markers, and each condition's collapse — are read once and cached by content like the graph's facts (decision 5); the registry is a source of the project stage; the verdicts are `snipe_graph::flags`, a pure function of the files, `[flags]`, the registry and the as-of date. Files `[files]` leaves out count for their reads; findings are reported in checked files only.
- **The test:** `crates/snipe-cli/tests/flags.rs` on `fixtures/flags` — one read per preset in JS/TS and in Python, a two-level wrapper in each, an inline marker and the registry, on two as-of dates; `fix --unsafe`; `flags accessors`; and `crates/snipe-graph/src/flags/` for the patterns, the facts, the wrapper fixpoint, the name resolution and the verdicts. `snipe init` writes no starter `flags.toml`, so [L10](0012_LAW-10-consumer-templates.md) adds no template.
- **Measured ([L8](0010_LAW-8-performance-budgets.md)), 2026-10-30, a debug build on the decider's Mac:** Bootstrap 5.3.8's `js/` and `site/` (129 JS/TS files, the corpus pin), `check --no-cache` with `js/recommended`: 1.17–1.40 s without `[flags]`, 1.93–1.98 s with all six presets — the project graph and the flag facts it then builds. The stage is opt-in and no reference workload sets `[flags]`, so no budget operation moves; the corpus counts of the five rules are 0 (no corpus repo has a `[flags]` table).
- **Not built:** a read through a destructured hook result (`const { newCheckout } = useFlags()`), a flag name assigned to a local variable before the read, a wrapper taking an options object, and JSX `{on && <A />}` collapse — each is a read the rules do not see, or a finding without an edit.

#### 12. The Python side: imports against the project's files, names a module binds, a class's ancestors

*W-185, 2026-11-17 (filed by Arpit, voice docket, 2026-11-09: "one item for the Python graph, the six rows on it"; W-186's PLC2701 waits on it).* The resolution of decision 2 (package roots, `__init__.py`, namespace packages, relative imports) already linked Python imports; this decision adds the questions a rule asks of the result, and the facts they read. They follow decision 6's shape: each is a `graph:` block of a rule with `scope: project`, run once per run over the linked modules, and none runs unless a rule names it.

| block | reports | fix |
|---|---|---|
| `cycle: { form: [import] }` (Python files) | each import whose target imports the importing module again; the route is named by dotted module names | none |
| `python: { imports: unresolved }` | an import of a module of the project that is not there | none |
| `python: { imports: unexported }` | `from m import x` where `m` is a project module that binds no `x` and has no submodule `x` | none |
| `python: { imports: beyond_top }` | a relative import with more dots than the file has package levels | none |
| `python: { imports: wildcard_unused }` | the names a `from m import *` brings in that the file never reads | none |
| `python: { imports: private }` | a `_name`, or a module path with a `_part`, imported from another top-level package (W-186; `__dunder__`, relative and `TYPE_CHECKING` imports excepted) | none |
| `python: { classes: ancestors }` | a class with more than `[graph] max_ancestors` (default 7) ancestors | none |

- **The facts added** (`FileFacts::py`, `ImportFact::{guarded, type_checking, stmt}`; `FACTS_VERSION` 8): every name bound at the module's top level, the literal `__all__` (and whether part of it is dynamic), whether the module may bind names the facts cannot see (`__getattr__`, `__path__`, `globals()`, `vars()`), whether the file touches `sys.path`, each class with its bases as written, and — only for a file with a `from m import *` — the names it reads that nothing in it binds. An import records the statement it is in, whether it sits under `try … except ImportError` (or a base of it, or a bare `except`), `if TYPE_CHECKING:` or `if sys.version_info …:` (Pylint's guards for an import failure), and whether it is in the `TYPE_CHECKING` branch itself. The semantic model gains `py_all` and `py_all_dynamic` (SR-SEMANTIC-MODEL).
- **What is read, and what is not (the hazards W-185 named).** Package roots are decision 2's: the repo root, `src/`, each `pyproject.toml` folder and its `src/`, a `setup.py` or `setup.cfg` folder, and the importing file's own folder. A **namespace package** (a folder without `__init__.py`) is a place other path entries may add to, so `unresolved` and `unexported` never judge an import through one. A **`src/` layout** resolves as any root. A **`sys.path` change** is not followed: a file that mentions `sys.path` or `addsitedir` is not judged by `unresolved`. Nothing reads `site-packages`, an environment or a `.pth` file ([L5](0007_LAW-5-no-model-in-the-engine.md)), so a package that is not installed, and every standard-library module, is out of reach of `unresolved`: Pylint's `import-error` is built for the project's own modules only. A guarded import is never reported by `unresolved` or `unexported`.
- **Relative imports.** `beyond_top` counts the levels as the folders, from the file's own folder up, that hold an `__init__.py`; a script outside a package has none, so it cannot use one. A folder without `__init__.py` ends the package, as Pylint reads it. The same count keeps `unresolved` and `unexported` from reporting what `beyond_top` already does.
- **Cycles.** `from pkg import b` is an import of `pkg` and, when `pkg/b.py` is a module, of `pkg.b` (Pylint's `_add_imported_module`); an import in the `TYPE_CHECKING` branch is not an edge; an import inside a function is. Each import that closes a cycle is reported, not one message per cycle.
- **Names a module binds.** `unexported` takes the module's top-level bindings of every kind plus, through `from x import *`, the names `x` brings in (its literal `__all__`, else its public names). A module whose names cannot all be known — `__getattr__`, `__path__`, `globals()`, a star import of a module outside the project or with a dynamic `__all__` — is never judged. `wildcard_unused` treats a name as read when the file reads it, lists it in its own `__all__`, or has it as a word in a string (quoted annotations, `eval`); an `__init__.py` is never judged (Pylint's `init-import` default).
- **Ancestors.** A class's bases are named through the file's imports (`from m import C`, `import m`, `import m as x`, `from pkg import mod`) and followed to the class in the project, through re-exports and star imports, to a depth of eight. Each distinct class counts once; a base from outside the project counts as one and never for its own ancestors, so the number can be under Pylint's and never over it; `object`, `tuple`, `dict`, `list` and `set` are not counted. A class table of one file stays [SR-PY-INFERENCE](0120_python-inference.md) decision 4's; this one crosses files for the count only. Whether the project's own type checker should answer the rows that need an imported class's methods or a call's return stays [W-177](../work/open/W-177-python-type-checker-research.md)'s and decision 8's question; nothing here answers it.
- **Cost ([L8](0010_LAW-8-performance-budgets.md)).** The graph is built only when a project rule is on (decision 5), and these six are in `py/project` only (opt-in), so `check_cold_10k` pays nothing for them. The added facts are read from the semantic model the file already builds (`py_facts`, one pass over its scope table and references); measured on 176 files of CPython's standard library, a debug build: 4.4–5.0 s with `py/recommended`, 6.0–6.4 s with `py/project` as well. `find_decl` enters a (module, name) once per search, because following every star import to the depth cap took minutes on a package of `__init__` modules. `FACTS_VERSION` 8 makes each cached entry be read once more.
- **Not built:** Pylint's `import-error` for a package that is not installed, `max-parents`'s ancestors of a base the project does not hold, `wildcard-import` re-exports through `__all__` chains beyond the first, and relative imports in a namespace package above a regular one.
- **The test:** `crates/snipe-graph/src/pynames_tests.rs` on virtual repos, and the six rules' cases in `packs/python/rules/py/` (`py/cyclic-import`, `py/import-error`, `py/no-name-in-module`, `py/relative-beyond-top-level`, `py/unused-wildcard-import`, `py/too-many-ancestors`), in `py/project`.

### Consequences

- **A cache and incremental relinking are required** to keep hook latency down.
- **Without types, method-level usage is out of scope.** The design prefers missing a finding to reporting a false one.
- **Dynamic code yields `info`-level "uncertain" results**, never errors.
- **The graph checks multi-file fixes** (W-162, 2026-11-08, [SR-MULTI-FILE-FIXES](0119_multi-file-fixes.md) safeguard 2): `snipe_graph::dangling` lists every reference that resolves to nothing — a relative import naming no file, a named or default import a project module does not export (a module with re-exports or none is not judged), an undefined CSS Module class, a markup or script class token no stylesheet defines — and a fix that adds one is refused (`crates/snipe-graph/src/dangling.rs`); a class token counts only when it named a class before (`introduced`).
- **Three graph fixes read other files** (W-162, 2026-11-08): `do: [add-dependency]` (`graph: import: { declared: false }`: the package added to the nearest `package.json` at the version `node_modules` holds, as choices `dependencies` and `devDependencies`), `do: [nearest-path]` (`resolves: false`: the specifier pointed at the project file nearest in spelling) and `do: [nearest-class]` (`module: { classes: undefined }`: `styles.x` corrected to the module's nearest class). The engine computes them (`crates/snipe-engine/src/graph_fixes.rs`); `snipe fix` applies them in its multi-file pass.
- **The false-positive rate is measured** (W-11 corpus run, 2026-10-22): **14 of 145 findings are false (9.7%)** — `graph/no-unused-exports` 11 of 142 (7.7%), `graph/no-unused-css-classes` 3 of 3 — and **none is one that config cannot express**, so the veto condition does not hold.
  - **Method.** Seven repos cloned at pinned commits; a release build of the engine; `snipe check --rule graph/no-unused-exports,graph/no-unused-css-classes` with only `preview = true` and the `js`, `py` and `css` presets (no `[graph]` section). Every finding was classified by hand, none sampled: the name was searched across the repo, then the use read. **False** means something does use the symbol (a framework, reflection, generated markup, a published surface); an export nothing uses is **true** even in generated or copied-in code. Each false one was then re-run with the config that expresses it.

    | repo @ commit | findings | true | false | the config that expresses the false ones |
    |---|---|---|---|---|
    | pallets/flask @ `d086db856be1` | 8 | 8 | 0 | — (dead `TypeVar`s, a never-raised exception, a leftover alias) |
    | encode/httpx @ `b5addb64f016` | 2 (css) | 0 | 2 | `keep = ["docs/css/**"]`: MkDocs' generated pages use the classes |
    | encode/starlette @ `1a3a401c0d33` | 1 (css) | 0 | 1 | the same |
    | pmndrs/zustand @ `382d29c485e6` | 4 | 0 | 4 | `entry = ["src/*.ts"]`: published from a build folder, so the root `package.json` is `private` and its `exports` name unbuilt paths |
    | excalidraw/excalidraw @ `1d4dc2c0e6e4` | 7 | 7 | 0 | — |
    | fastapi/full-stack-fastapi-template @ `b1125d883948` | 114 | 114 | 0 | — (74 in generated `*.gen.ts` clients, 38 in a copied-in shadcn/ui kit, 2 test helpers; `keep` silences them if wanted) |
    | django/djangoproject.com @ `c78c1306b313` | 9 | 2 | 7 | `registrars = ["stat"]` (a local registry decorator, 4); `keep = ["**/models.py"]` (Django models reached through `Metric.__subclasses__()` and a `ForeignKey("Component")` string, 2); `entry = ["docs/sphinx_ext/*.py"]` (a Sphinx `setup()`, 1) |

  - **Fixed during the run.** On `main` at `68b5c2c` the same corpus gave 149 findings, 27 false (18%). Defaults: unittest's `test*.py` (Django's `tests.py`, 9) and Django's template-library decorators (4) are now entries and registrars (decision 3). Engine: module augmentation now counts as a use (zustand's `StoreMutators`); a stylesheet linked from HTML was an entry and so never checked; and the `python` copy of `graph/no-unused-exports` listed fewer kinds, so a TypeScript repo lost its `interface` and `enum` findings (10 here) when it loaded last ([SR-RULE-PACKS](0101_rule-packs.md) decision 2).
  - **What it does not measure.** Missed findings: a published package whose `exports` point at a build folder is kept whole (excalidraw's six packages), a file nothing imports is not judged, and SCSS is not read. The CSS sample is three findings.

- **Built 2026-12-16.** `graph/untested-function`, `graph/function-coverage` and the new-code coverage finding carry the three parts of [L12](0014_LAW-12-every-message-explains-itself.md) (`what` names the function and its coverage, `why` the minimum, `after_fix` the effect of adding a test); the graph's behaviour did not change. (W-200, closed 2026-12-16)
- **Built 2026-12-19.** A Python module's facts carry each class's methods (name, `async`, decorators, parameters with kind and default), decorators and metaclass (`PyClass`, `PyMethod`, `PyParam`); `FACTS_VERSION` is `graph-facts-10`, so every cached facts value is read again once ([SR-PY-INFERENCE](0120_python-inference.md) decision 8; W-205)
- **Built 2026-12-20.** A Python class's facts also say whether a base cannot be followed (`opaque`), which bases are subscripted, the names its body assigns, and the attributes each method sets on `self`; `FACTS_VERSION` is `graph-facts-11`. The per-file class rules take these facts for an imported base with `snipe_graph::extract`, from a file read through the file context ([SR-PY-INFERENCE](0120_python-inference.md) decision 8; W-205)

### Alternatives considered

- **Knip and Vulture as the core:** rejected. Two tools and two output formats, and no shared symbol identity for deprecations. Both are permissive, so they remain possible adapters.
- **Resolve with the TypeScript compiler or pyright:** rejected. It needs a Node or Python runtime, which breaks [L6](0008_LAW-6-python-and-node-packages.md), and it's slow.

### Reference (required)

- [Knip configuration](https://knip.dev/reference/configuration): entry points, workspaces, plugins and tags.
- [Vulture](https://github.com/jendrikseipp/vulture): Python dead code, confidence levels and whitelists.
- [import-linter contract types](https://import-linter.readthedocs.io/en/stable/contract_types/): layer and forbidden-import contracts.

### Veto condition

**Reopen this decision if:** a real repo's unused-export report contains a false positive that no entry, keep or decorator setting can express.

**How to check it:** `the corpus run (`W-11`) reports zero false positives that config can't express`

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-PROJECT-GRAPH](0103_project-graph.md) · [SR-SEMANTIC-MODEL](0123_semantic-model.md) · [SR-BASELINE](0104_baseline-and-deprecations.md)

**Project docs** — [`docs/DESIGN.md`](../docs/DESIGN.md)
