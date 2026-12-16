# Documents

> Functional spec of this theme. Read before working on it; its shared vocabulary (person, item, admin, share) is in [families-and-sharing.md](families-and-sharing.md).

## Vision

The family's paperwork, which you can ask questions.

## Definitions

| Term | Definition |
| --- | --- |
| Document | A personal or family file: school letter, energy bill, contract… |
| Category | A kind of document: school, energy, health… |
| Question | A natural-language question about the documents. Its answer cites the source documents. |
| Extracted data | Dates and amounts read from documents: a deadline, a consumption figure. |

## Scope

- Store personal and family documents.
- Answer questions such as:
  - "When should I re-enroll my daughter at school for next year?"
  - "Did I save energy compared to last year?"

## Observations

- An answer only uses the documents the person asking is allowed to see.
- Some questions need extracted data, not just a passage of text: comparing consumption across two
  years means reading the figures on the bills.

## Open questions

- How do documents come in: upload, photo, forwarded email?
