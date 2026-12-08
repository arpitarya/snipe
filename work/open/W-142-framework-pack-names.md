---
type: Handoff
name: W-142
description: "Arpit, 2026-10-30 (voice): the registry names of the packs W-139 builds — five PyPI framework packs (pending publishers) and the npm testing and nextjs packs (was W-147, first publish by hand) — bound just before the release that carries them. Merged 2026-10-30."
item: W-142
filed: 2026-10-30
filed_by: "Arpit (Cowork, Opus 5.5)"
updated: 2026-11-24
updated_by: "Arpit (Cowork, Opus 5.5): the voice docket's ruling written back"
ball: arpit
---

# W-142 — Registry names for the new packs

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Wait until the packs and the two new data packages (W-182 built 2026-11-17, W-187) are ready to release | names bound when they are needed, all at once | 🟢 ready: the five packs are built (W-139 closed 2026-11-09), W-182 and W-187 closed 2026-11-19 |
| 2 | Claude, in Chrome: pypi.org → *Publishing → Add a pending publisher*, once per name; Arpit checks and submits — **just before the release that carries the packs** (ruled 2026-11-24) | `publish.yml` can create each project | 🔴 Arpit says when the release is, then submits |
| W-147 | npm: first publish of the `testing` and `nextjs` packs' names — merged in; its steps under [§ W-147](#merged-in-w-147) | one item, not two | ⏳ — see § |

**Merged 2026-10-30 (Arpit, text):** *"There are too many work items. See if we can review all the work items and merge them into few of them."* → *"go ahead, merge them."* Merged in: W-147.

**Arpit, 2026-10-30 (voice):** *"Give each framework its own pack."* · on the names: *"with anything that you recommend."*

**Model:** Cowork with Claude in Chrome; Arpit submits.

**Arpit, 2026-11-05 (voice docket):** *"Go with the recommendation."* — nothing now; the pending publishers, the four npm first publishes and their trusted publishers are done just before the release that carries the packs, once W-139 is ready.

**Arpit, 2026-11-24 (voice docket, Cowork):** asked whether the five framework packs stay PyPI-only or go to npm too — *"Keep it that way."*; asked whether to bind the names now or just before the release — *"Just before the release."* Filed on *"file it."* So L6's table is unchanged and the row stays with the decider until he names the release.

## The names (all free on PyPI, checked 2026-10-30 08:30)

| pack | PyPI | its Fux index (L6 decision 12) |
|---|---|---|
| Django | `snipelint-rules-django` | `snipelint-rules-django-fux-index` |
| FastAPI | `snipelint-rules-fastapi` | `snipelint-rules-fastapi-fux-index` |
| Airflow | `snipelint-rules-airflow` | `snipelint-rules-airflow-fux-index` |
| NumPy | `snipelint-rules-numpy` | `snipelint-rules-numpy-fux-index` |
| pandas | `snipelint-rules-pandas` | `snipelint-rules-pandas-fux-index` |

Form values for each: owner `arpitarya` · repository `snipe` · workflow `publish.yml` · environment `pypi`.

**Added 2026-11-05 by W-145 (closed):** the `tailwind` pack and its provider need their names too, before the release that carries them —

| package | registry | its Fux index |
|---|---|---|
| `snipelint-rules-tailwind` | PyPI (pending publisher, as above; add it to `publish.yml`'s `PENDING`) | `snipelint-rules-tailwind-fux-index` |
| `@snipelint/rules-tailwind` | npm (first publish by hand, as `nextjs`'s in § W-147) | `@snipelint/rules-tailwind-fux-index` |
| `@snipelint/provider-tailwind` | npm (first publish by hand; `publish.yml` uploads it in the binaries' tier, before the packs) | — (holds no rules) |

**Added 2026-11-05 by W-166:** the browser-support data package (L6 decision 15) needs its names before the release that first carries it —

| package | registry | its Fux index |
|---|---|---|
| `snipelint-data-browsers` | PyPI (pending publisher, as above; add it to `publish.yml`'s `PENDING`) | — (holds no rules) |
| `@snipelint/data-browsers` | npm (first publish by hand) | — (holds no rules) |

**Added 2026-11-08 by W-175:** the polyfill data package (L6 decision 15; ruled by Arpit the same day) needs its names before the release that first carries it —

| package | registry | its Fux index |
|---|---|---|
| `snipelint-data-polyfills` | PyPI (pending publisher, as above; add it to `publish.yml`'s `PENDING`) | — (holds no rules) |
| `@snipelint/data-polyfills` | npm (first publish by hand) | — (holds no rules) |
| `snipelint-data-confusables` | PyPI (pending publisher, as above; add it to `publish.yml`'s `PENDING`) | — (holds no rules) |
| `@snipelint/data-confusables` | npm (first publish by hand) | — (holds no rules) |

*Added 2026-11-17 by W-182:* the confusables table (Unicode's `confusables.txt`; L6 decision 15, L11 D-54) is the third data package, built and checked in `data-packages/confusables`; its two names are above.


**PyPI only:** L6 ships `python` and `security-python` on PyPI alone (*"each registry carries only the packs its users install"*); these five follow them. Said by voice as also on npm (`@snipelint/rules-django` …) — not filed; say so if npm is wanted, and L6's table changes with it.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 | ten pending publishers saved | ⏳ |
| 2 | the release that ships the packs creates the five projects | ⏳ |

## Blockers

None from other items: W-182 and W-187 (the two data packages) closed 2026-11-19 and W-139 closed 2026-11-09, so every package is built. What is left is the decider's: name the release (ruled 2026-11-24: bind just before it), then step 2.

## Record affected

[SR-PACKAGES](../../records/0107_packages.md) · L6 decision 11 (W-139 writes the amendment) · RELEASING.md.

## Hazards

- A pending publisher reserves nothing; bind close to the release.
- [W-150](W-151-release-0-4-1.md) (was B-063): Fux-index packages are not uploaded by `publish.yml` yet.

## Reference

[W-139](../../archive/open/W-139-rule-parity-build.md) · [W-134](W-151-release-0-4-1.md) (the same steps for `deps`)

## Merged in: W-147

<a id="merged-in-w-147"></a>

**W-147 — npm: first publish of the `testing` and `nextjs` packs' names**, merged into W-142 on 2026-10-30; its file is archived at [`archive/open/W-147-testing-nextjs-npm-first-publish.md`](../../archive/open/W-147-testing-nextjs-npm-first-publish.md). As it stood:

### At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Wait until the release that carries the two packs | the names are bound when they are needed | ✅ the packs are built (W-139 closed 2026-11-09); bound with the rest, step 1 above |
| 2 | Arpit publishes the four names below once by hand, as RELEASING.md does for a new pack | the names exist on npm | 🔴 Arpit |
| 3 | Add `arpitarya/snipe` · `publish.yml` · `npm` as each package's trusted publisher | every later release publishes them from CI | 🔴 Arpit |

**Arpit, 2026-10-30 (voice):** testing pack — *"Let's create it."* · *"The next JS pack. Let's create it."*

**Model:** NONE for steps 2–3 — npm has no pending publisher; only Arpit's npm login can publish a new name.

### The names

| pack | npm | its Fux index (L6 decision 12) |
|---|---|---|
| testing (Jest, Vitest, Testing Library, Playwright) | `@snipelint/rules-testing` | `@snipelint/rules-testing-fux-index` |
| Next.js | `@snipelint/rules-nextjs` | `@snipelint/rules-nextjs-fux-index` |

**npm only:** Python's test rules live in `python`; Next.js is JavaScript. Under the `@snipelint` scope, so no outside name can take them.

### Definition of done

| DoD | what | state |
|---|---|---|
| 1 | All four names on npm with a trusted publisher | ⏳ |
| 2 | The next release publishes both packs from `publish.yml` | ⏳ |

### Blockers

None: W-182 and W-187 (the two data packages) closed 2026-11-19 and W-139 closed 2026-11-09, so every package is built. What is left is the decider's: step 2.

### Record affected

[SR-PACKAGES](../../records/0107_packages.md) (the names) · L6 decision 11 (W-139 writes the amendment) · RELEASING.md.

### Hazards

- [W-150](W-151-release-0-4-1.md) (was B-063): `publish.yml` does not upload Fux-index packages yet; the fux-index names are bound by hand regardless.
- Until both names have a trusted publisher, `publish.yml`'s trust check stops a release carrying the packs.

### Reference

[W-139](../../archive/open/W-139-rule-parity-build.md) · [W-144](../../archive/open/W-144-rule-parity-round-2.md) · [W-135](W-151-release-0-4-1.md) (the same steps for `deps`) · [W-142](W-142-framework-pack-names.md) (PyPI's five)
