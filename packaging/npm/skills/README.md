# snipe skills

Every file [snipe](https://github.com/arpitarya/snipe) writes for a coding
agent — the skills, the steering and instruction files, the custom agent, the
hook and MCP registrations, the trigger evals — in one package, released with
snipe at the same version.

| registry | install |
|---|---|
| npm | `npm i -D @snipelint/skills` |
| PyPI | `pip install snipelint-skills` or `uv add --dev snipelint-skills` |

It depends on `snipelint` at exactly its own version, so one install brings the
engine the skills were written for. The snipe binary carries none of these
files: `snipe init --agents` and `snipe sync-agents` read them from this
package, and refuse (exit 2, with the install line) when it is missing or is
another version.

```bash
snipe init --agents claude,copilot,kiro   # or add [agents] targets to snipe.toml
snipe sync-agents                         # rewrite the agent files from this package and your rules
```

snipe looks for it in `node_modules/@snipelint/skills` from the project upwards,
then `snipelint_skills/` in the project's Python environment (`$VIRTUAL_ENV`, else
`.venv/`), then beside the snipe binary itself (a `pipx` or `uvx` install).
`SNIPE_SKILLS=<folder>` names another place.

The files are `templates/agents/` of the snipe repository, byte for byte, plus
`snipelint-skills.json`, which names the version. MIT licensed.
