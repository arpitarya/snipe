# templates/ — every file snipe writes into a consumer's repo

The registry of [SR-LAW-10](../records/0012_LAW-10-consumer-templates.md) (L10):
**one row per template**, laid out as `templates/<area>/<path as it lands>`. Code computes
values and fills a template's `{{name}}` slots; no consumer text lives in code. To change
what consumers receive, edit the template here — the diff is the change.

- **A template is used byte for byte.** `{{name}}` is a slot, `\{{` writes a literal `{{`,
  and there is nothing else: no conditions, no loops (an optional section is its own
  template, rendered into a slot). A file whose last line ends in a slot has no final newline.
- **Embedded at build time** (`crates/snipe-core/src/template.rs`), so both packages are
  complete and identical and nothing is read from disk at run time — **except `agents/`**,
  which is never embedded: it ships byte for byte as the skills package, `@snipelint/skills`
  and `snipelint-skills`, and `init --agents` and `sync-agents` read it from the installed
  package (W-77; SR-LAW-10 decision 6, SR-AGENT-SURFACES decision 8). An `agents/` template
  is two edits: the file and its row; the test refuses one in `TEMPLATES`.
- **Adding any other template** is three edits: the file, one `t!("<path>")` line in `TEMPLATES`, one
  row below. `cargo test -p snipe-core` fails until all three agree, and until its fixture
  fills exactly the slots it has.
- **Not here:** data snipe serialises from state (baseline, deprecations, the deps snapshot,
  the cache), fixed source, reports, and a pack rule copied by `rules eject`
  (SR-LAW-10 decision 2).

| template | lands at | written by | record |
|---|---|---|---|
| `agents/agents/snipe-rule-author.md` | .claude/agents/snipe-rule-author.md, .github/agents/snipe-rule-author.agent.md | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/agents/snipe-rule-porter.md` | .claude/agents/snipe-rule-porter.md, .github/agents/snipe-rule-porter.agent.md | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/always-on.md` | the body of the `CLAUDE.md` and `AGENTS.md` blocks and of `.kiro/steering/snipe.md` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/block.md` | the marker block in `CLAUDE.md` and `AGENTS.md` (the merge stays in code) | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/claude/hook-group.json` | the `PostToolUse` entry of `.claude/settings.json` and the Cowork `hooks.json` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/claude/pre-hook-group.json` | the `PreToolUse` entry of `.claude/settings.json` and the Cowork `hooks.json`: `snipe hook --pre` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/codex/config.toml` | printed, not written: what to add to `~/.codex/config.toml` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/copilot/hook.json` | .github/hooks/snipe.json | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/copilot/instructions.md` | .github/instructions/snipe-<language>.instructions.md | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/copilot/mcp-server.json` | the `snipe` entry of `.vscode/mcp.json` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/cowork/hooks.json` | .claude/plugins/snipe/hooks/hooks.json | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/cowork/mcp.json` | .claude/plugins/snipe/.mcp.json | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/cowork/plugin.json` | .claude/plugins/snipe/.claude-plugin/plugin.json | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/evals/triggers.json` | not written: the trigger evals of every skill (decision 5) | tests only | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/kiro/hook.json` | .kiro/hooks/snipe.json | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/kiro/steering-language.md` | .kiro/steering/snipe-<language>.md | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/kiro/steering.md` | .kiro/steering/snipe.md | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/mcp-server.json` | the `snipe` entry of `.mcp.json`, `.kiro/settings/mcp.json` and the Cowork `.mcp.json` | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/note-block.md` | the generated note inside a marker block, a steering or an instructions file | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/note-skill.md` | the generated note after a skill's or the agent's frontmatter | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/path-scoped-rule.md` | one rule line in a per-language instructions file | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/path-scoped.md` | the body of a per-language instructions file | `sync-agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-author-rule/SKILL.md` | `<agent>/skills/snipe-author-rule/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-ci-triage/SKILL.md` | `<agent>/skills/snipe-ci-triage/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-debug-rule/SKILL.md` | `<agent>/skills/snipe-debug-rule/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-explain/SKILL.md` | `<agent>/skills/snipe-explain/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-fix/SKILL.md` | `<agent>/skills/snipe-fix/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-migrate/SKILL.md` | `<agent>/skills/snipe-migrate/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-pack/SKILL.md` | `<agent>/skills/snipe-pack/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-port-rule/SKILL.md` | `<agent>/skills/snipe-port-rule/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-review/SKILL.md` | `<agent>/skills/snipe-review/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-rules-from-reviews/SKILL.md` | `<agent>/skills/snipe-rules-from-reviews/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-setup/SKILL.md` | `<agent>/skills/snipe-setup/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-suppress/SKILL.md` | `<agent>/skills/snipe-suppress/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-upgrade/SKILL.md` | `<agent>/skills/snipe-upgrade/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `agents/skills/snipe-write/SKILL.md` | `<agent>/skills/snipe-write/SKILL.md` — .claude/skills, .github/skills, .agents/skills, .kiro/skills, the Cowork plugin | `sync-agents`, `init --agents` | [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| `ci/github/autofix-suggest-job.yml` | rendered into the slot `suggest_job` of `ci/github/snipe-autofix.yml` with `--unsafe` | `init --ci <provider> --autofix` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 12 |
| `ci/github/snipe-autofix.yml` | .github/workflows/snipe-autofix.yml | `init --ci <provider> --autofix` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 12 |
| `ci/github/snipe.yml` | .github/workflows/snipe.yml — the check workflow, `uses: arpitarya/snipe@v<version>` | `init --ci github` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 12a |
| `ci/gitlab/autofix-suggest-job.yml` | rendered into the slot `suggest_job` of `ci/gitlab/snipe-autofix.yml` with `--unsafe` | `init --ci <provider> --autofix` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 12 |
| `ci/gitlab/snipe-autofix.yml` | .gitlab/snipe-autofix.yml | `init --ci <provider> --autofix` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 12 |
| `git-hooks/commit-msg` | the git hooks folder's `commit-msg` | `init --git-hooks commit-msg` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `git-hooks/post-commit` | the git hooks folder's `post-commit` | `init --git-hooks` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `git-hooks/pre-commit` | the git hooks folder's `pre-commit` | `init --git-hooks` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `init/.snipe/rules/README.md` | .snipe/rules/README.md | `init` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `init/.snipe/spell/words.txt` | .snipe/spell/words.txt, before `spell learn` fills it (never overwritten) | `init`, and `spell learn` when the file is missing | [SR-SPELL](../records/0116_spell.md) |
| `init/snipe-agents.toml` | the `[agents]` section of `snipe.toml` | `init --agents` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `init/snipe.toml` | snipe.toml | `init` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `init/gitignore` | the line `init` adds to `.gitignore` (the merge stays in code) | `init` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `migrate/snipe.toml` | snipe.toml | `migrate <tool> --write` (printed without it) | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 15 |
| `migrate/lint.toml` | the `[lint]` section of that snipe.toml: the tool's line suppressions as aliases (eslint, biome, ruff) | `migrate <tool>` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 15 |
| `migrate/preview.toml` | the `preview = true` lines of that snipe.toml, when a mapped rule is `preview` | `migrate <tool>` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 15 |
| `new-rule/example.md` | .snipe/rules/<namespace>/<name>.md — one language's Don't/Do pair | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/fix-exception.md` | .snipe/rules/<namespace>/<name>.md — the `fix_exception:` line of a `manual` rule | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/fix-line.md` | .snipe/rules/<namespace>/<name>.md — the `fix:` line of the rule block | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/fix-reason.md` | .snipe/rules/<namespace>/<name>.md — the `fix_reason:` line | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/how-to-fix.md` | .snipe/rules/<namespace>/<name>.md — the `## How to fix` section of a `manual` rule | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/matcher-file.md` | .snipe/rules/<namespace>/<name>.md — the `match:` block of a file rule | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/matcher-project.md` | .snipe/rules/<namespace>/<name>.md — the `graph:` block of a project rule | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/rule.md` | .snipe/rules/<namespace>/<name>.md — the rule file | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| `new-rule/scope-project.md` | .snipe/rules/<namespace>/<name>.md — the `scope: project` line | `new-rule` | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
