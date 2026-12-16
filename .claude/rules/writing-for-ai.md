# Writing for agents

Applies to everything written: functional specs, technical docs, the harness (`CLAUDE.md`, rules,
skills, agents). An agent reads with a limited context: every token read is a token less for the
task, and a long context degrades answers (context rot).

## Loading

- `CLAUDE.md` and unscoped rules are loaded in every session: they hold only what every session
  needs.
- A rule for some files only is scoped with `paths:`.
- Details live in a skill or a doc, loaded on demand; always-loaded text keeps the pointer, with its
  subject.
- Each docs folder has a `README.md` index: one line per file, its subject and when to read it.

## Shape of a document

- One topic per file, about 150 lines at most; beyond, split.
- The first lines say what the doc is and when to read it.
- Tables and lists rather than prose.
- Stable IDs (B1, ADR-3…), so that others cite instead of copying.
- One source of truth per fact: link to it, never copy it.
- Current state only: git keeps the history; a resolved question leaves the open questions.

## Sessions and agents

- One session per unit of work (a discovery, a ticket); the handoff is written (spec, ticket), never
  the conversation.
- A subagent gets pointers (paths, IDs), not pasted content; it returns a conclusion, not dumps.
