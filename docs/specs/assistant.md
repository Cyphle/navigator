# Assistant & AI features

> Functional spec of this theme. Read before working on it; its shared vocabulary (person, item, admin, share) is in [families-and-sharing.md](families-and-sharing.md).

## Vision

Say what you want; Navigator knows what to do. "Add this expense" is enough: the assistant finds the
right theme and acts.

## Definitions

| Term | Definition |
| --- | --- |
| AI feature | A smart capability inside one theme, usable on its own: expense optimization in [budget](budget.md), questions in [documents](documents.md). |
| Assistant | A conversation that works across every theme and uses their features and AI features. A main feature of Navigator. |

## Approach

1. Build AI features inside each theme, independently.
2. Then build the assistant, which wraps them all.

## Known AI features

| Theme | AI feature |
| --- | --- |
| Budget | Expense optimization: analyzes spending and gives advice. |
| Documents | Answers natural-language questions from the documents. |
