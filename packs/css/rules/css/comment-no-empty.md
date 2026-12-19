---
id: css/comment-no-empty
title: "No empty comments"
languages: [css, scss]
fix: auto
on_edit: false
fix_reason: "Deletes a placeholder still being filled in, so save and the agent hook leave it for snipe fix."
stability: stable
ported_from: [stylelint/comment-no-empty]
since: 0.1.0
---

Every comment has some text.

**Why:** An empty comment carries nothing and is usually left over from an edit.

```snipe
native: css/comment-no-empty
message:
  why: "An empty comment carries nothing and is usually left over from an edit"
  after_fix: "The empty comment is gone; nothing else in the stylesheet changes"
```

## Examples

### CSS

#### Don't

```css
/**/
a {
  color: red;
}
```

#### Do

```css
a {
  color: red;
}
```
### SCSS

#### Don't

```scss
/**/
a {
  color: red;
}
```

#### Do

```scss
a {
  color: red;
}
```
