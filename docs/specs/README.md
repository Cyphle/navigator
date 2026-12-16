# Functional specs

Functional vision and definitions of Navigator's themes. High level for now: each theme will be
detailed later, one at a time.

> **Navigate through your life.** The application that helps you organize and run happily with your
> life and your family's.

## Themes

| Theme | Vision | Spec |
| --- | --- | --- |
| Families & sharing | Every item belongs to someone and is visible only to the circle they choose. | [families-and-sharing.md](families-and-sharing.md) |
| Magic lists | Lists that fill themselves and can be reused. | [magic-lists.md](magic-lists.md) |
| Documents | The family's paperwork, which you can ask questions. | [documents.md](documents.md) |
| Budget | Know where you stand and what's coming, without connecting your bank. | [budget.md](budget.md) |
| Calendar | Who does what, and when, in the family. | [calendar.md](calendar.md) |
| Photo albums | Share family memories with the right people. | [photo-albums.md](photo-albums.md) |
| Assistant & AI features | Say what you want; Navigator knows what to do. | [assistant.md](assistant.md) |

## Principles

- **Families & sharing is the base.** Every other theme relies on its definitions: person, owner,
  share.
- **Themes are independent.** No links between themes for now (for example between dated tasks and
  task lists).
- **AI comes in two steps.** First, AI features built inside a theme, each on its own. Then the
  assistant, which wraps them all.
