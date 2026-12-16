# Brainstorm 01 — Opening

Report of the opening session of the functional brainstorm (2026-12-14).

## Context

Navigator restarts from scratch. This session sets the pitch and the functional domains; nothing is
decided yet.

## Pitch

> **Navigate through your life.** The application that helps you organize and run happily with your
> life and your family's.

## Functional domains

| Domain | What we know |
| --- | --- |
| **Families and sharing** (core) | create families: immediate, in-laws, extended; share an item with a whole family, with some members, with guests; restrict access; keep personal items |
| "Magic" lists | grocery lists, reusable lists (holiday packing), cooking recipes, etc. |
| Documents + RAG | personal and family documents; natural-language questions ("when should I re-enroll my daughter at school?", "did I save energy compared to last year?") |
| Bank accounts | simple and effective; **no banking API**; forecast budgets (groceries, leisure…), recurring expenses |
| Calendar | appointments, tasks, kids' sports classes, etc. |
| Photo albums | — |

## Observations

### Families and sharing

- A person belongs to **several families** (their household, their in-laws, their parents): a
  family is a group, not an attribute of the person.
- Are families nested (household ⊂ immediate family ⊂ extended family) or independent, overlapping
  groups? The choice changes the whole sharing model.
- Members **without an account** exist: young children, grandparents who are not online. They must
  be able to carry an appointment, a document, a list.
- **Separation** (divorce, leaving a household): who keeps the shared items?
- The RAG must **respect access rights**: an answer only relies on documents visible to the person
  asking.

### Domains

- **Lists**: "magic" is yet to be defined — reusable templates, sorting by aisle, recipe → grocery
  list, suggestions from history, real-time shared check-off?
- **Documents**: the energy question requires **extracting data** (consumption from bills), not just
  finding a text. How do documents come in: upload, photo, forwarded email?
- **Bank**: with no API, transactions come in by manual entry or file import (CSV, OFX). Is the need
  tracking actuals, forecasting, or both?
- **Calendar**: sync with existing calendars (Google, Apple)? Is an event assigned to a member (who
  takes the child to sports)?
- **Photos**: the most expensive domain (storage) and the most competitive. What is its own value?

### Where the value lies: links between domains

| From | To | Example |
| --- | --- | --- |
| Recipe | Grocery list | the week's ingredients |
| Document | Calendar | re-enrollment date → reminder |
| Calendar | List | leaving on holiday → packing list |
| Document | Bank | bill → recurring expense |

The pitch talks about an **assistant**: does interaction go through a conversation (the
orchestrator), through classic screens, or both?

## Open questions

1. Families: nested or independent groups? Roles (admin, member, child, guest)?
2. Sharing: items personal by default, or shared with the household by default?
3. Interaction: conversation, screens, or both? Mobile or web first?
4. For whom first: your own household, or families in general?
5. Priority: which domain first, after families?
6. Lists: what does "magic" mean?
7. Bank: tracking actuals, forecasting, or both? How do transactions come in?
8. Photos: why in Navigator rather than an existing service?
