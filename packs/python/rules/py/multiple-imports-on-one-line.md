---
id: py/multiple-imports-on-one-line
title: "One module per `import` statement"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/E401, pylint/multiple-imports]
since: 0.1.0
---

Each `import` statement imports one module; `import os, sys` is split into one line per module.

**Why:** One import per line keeps diffs and merges clean and lets import sorting work line by line.

```snipe
native: py/multiple-imports-on-one-line
message:
  why: "One import per line keeps diffs and merges clean and lets import sorting work line by line"
  after_fix: "Each module has its own `import` line, so a diff that adds or removes one stays small"
```

## Examples

### Python

#### Don't

```py
import os, sys
```

#### Do

```py
import os
import sys
```

## Differences from the source

`from module import a, b` is not affected; it imports from one module.
