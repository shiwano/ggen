---
name: ggen-prose-trim
description: Cut redundant and meta prose from what a change just touched — skills, guides, docs, AGENTS.md, code comments, CLI output strings. Use after writing or editing any of them, or on /ggen-prose-trim.
user-invocable: true
argument-hint: "[path | git-ref]"
---

Delete the explanation an agent adds by reflex, in any doc, comment or output string. Done = every changed `.md` line, comment and output string carries only facts the reader acts on.

## Scope

- Default: the working diff — `git diff HEAD` plus untracked files. `$ARGUMENTS` overrides with a path, or a ref to diff against (`main`, `HEAD~3`).
- In scope: Markdown, code comments and user-facing strings in changed source files, including Rust, Python and TypeScript.
- Only lines the diff touched — untouched prose is out of scope unless `$ARGUMENTS` names the file.
- Edit skill sources under `.agents/skills/`.

## Cut

- Contrastive definitions — "a bad draw, not a bad prompt", "it reads as an X and is not one". Keep the assertion, drop the foil.
- Rationale clauses — "so that…", "which means…", "because…" hung off a rule that stands without them.
- Evidence and provenance — measurements, benchmarks, "we found", "testing showed", how the conclusion was reached. The conclusion ships; the investigation does not.
- Mechanism the reader cannot act on.
- Restatement of a sibling skill, `AGENTS.md`, a type or a schema. Route to the owner in one line.
- Meta-commentary on the document — "this section covers", "as mentioned above", "note that", "it's worth mentioning".
- Self-justification — "this is deliberate", "not an oversight", "for clarity", and justifying an omission ("X is in AGENTS.md, won't re-explain") — leave it out silently.
- Editorializing — "simply", "just", "powerful", "elegant", "of course".
- Recap — "In summary", a closing paragraph that repeats the bullets above it.
- A comment restating its code — the default is no comment; keep one only where intent cannot be recovered from the code.

## Keep

- A fact that changes what the reader does — in an output string, the consequence of the command that printed it.
- A non-obvious constraint, failure mode, or footgun ("from 1.1 up the model drops phonemes").
- A rule's inline why — `rule — why`, one line.
- A skill's opening scope/done sentence.
- Model verification results and platform limitations.
- Anything the user asked for explicitly.

## Procedure

1. List the changed files in scope.
2. Read each file in full, then judge only the changed lines against Cut.
3. Apply deletions with Edit, folding the remainder into the surrounding line; never leave a stub.
4. Re-read each edited passage cold. If a cut took a fact with it, restore that fact alone.
5. Run the relevant tests when editing source files.
6. Report one line per file: what was cut.

## Don't

- Don't rewrite for style, reorder, or reword — this skill only deletes.
- Don't cut a section for being long — redundancy is the signal.
