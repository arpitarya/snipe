---
id: md/first-line-heading
title: "A document starts with its title heading"
languages: [markdown]
fix: suggest
fix_reason: "the choices are promoting a first heading of another level to the title, or moving the document's title up to the top; a document with neither is manual"
fix_exception: authored
stability: preview
options:
  level: { type: "integer", default: 1, description: "the level of the title heading" }
  allow_preamble: { type: "boolean", default: false, description: "allow text before the title heading" }
ported_from: [markdownlint/MD041, biome/nursery/useTopLevelHeading]
since: 0.1.0
---

The first block of a document, after any front matter and HTML comments, is a level-1 heading — Markdown, or an HTML `<h1>`. A front matter `title:` counts as the heading.

**Why:** The first heading names the document for readers, search results and tools that build navigation from it.

```snipe
native: md/first-line-heading
message:
  why: "The first heading names the document for readers, search results and tools that build navigation from it"
  after_fix: "The document opens with its title heading, so renderers, tables of contents and readers know what it is"
```

## How to fix

1. Write a heading that names the document.
2. Put it first, above any introduction.

## Examples

### Markdown

#### Don't

````md
This tool formats code.

# Formatter
````

#### Fixed

````md
# Formatter

This tool formats code.

````

#### Do

````md
# Formatter

This tool formats code.
````
