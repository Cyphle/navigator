# Families & sharing

> Functional spec of the base theme. Read before working on any theme: all rely on its definitions and behaviors.

## Vision

Every item is visible only to the circle its admins choose. This is the core of Navigator: every
other theme relies on it.

Nobody owns a family: you belong to it. Some members have the right to manage it. This vocabulary
holds for every item in the application, not only for families: there is no owner, there are
**admins**.

## Definitions

| Term | Definition |
| --- | --- |
| Person | A member of one or more families, with or without an account (a baby, a grandparent who does not use the app). |
| Family | A named group of persons: immediate family, in-laws, extended family… |
| Item | Anything a person creates in Navigator: a family, a list, a document… |
| Creator | The person who created an item. An item has exactly one creator, who never changes. |
| Admin | A person with admin rights on an item: they manage it (for a family: add and remove members). |
| Member | A person who belongs to a family. |
| Share | Gives an audience access to an item. |
| Audience | Who a share targets: a whole family, minus excluded members, or a guest. |
| Guest | Someone outside the family, with limited access. |
| Personal item | An item visible to a single person: its only admin, with no member and no share. |

## Behaviors

### Admin rights

| # | Behavior |
| --- | --- |
| B1 | Every item has exactly one creator, who never changes. |
| B2 | The creator of an item is an admin of it by default. |
| B3 | An admin can give admin rights on an item to another person. |
| B4 | An item always has at least one admin. |
| B5 | The creator can lose their admin rights, as long as another admin remains. |
| B6 | An item with no member and no share is visible to its admins only. |

### Families

| # | Behavior |
| --- | --- |
| B7 | A person can belong to several families. |
| B8 | A family can include persons without an account. |
| B9 | A family's admins add and remove its members. |
| B10 | A family is visible to its members. |

### Sharing

| # | Behavior |
| --- | --- |
| B11 | An item shared with a family is visible to all its members by default. |
| B12 | Individual members can be excluded from a family share. |
| B13 | Removing a share removes the access it gave. |
| B14 | A person who leaves a family loses access to all that family's shares. |

## Walking skeleton

The family is the only item: it tests "visible only to its circle" without another item type.

| Slice | Behaviors |
| --- | --- |
| A person creates a family: they are its admin, and it is visible to them only. | B1, B2, B6 |
| An admin adds a member who has an account: the member sees the family. | B9 (add), B10 |

An admin finds the person to add by exact username or email. Search by name is left out for now:
it would let anyone find every person in Navigator.

## Scope

- Create families.
- Share an item with a whole family, minus excluded members, or with guests.
- Restrict access to an item.
- Keep items personal.

## Later (epics)

- **Exclusion by criteria**: exclude a group from a family share ("remove the children"). Needs a
  definition of a child (an age limit?). Complex: discussed later.

## Open questions

- Are families nested (household ⊂ immediate family ⊂ extended family), or separate groups that
  overlap?
- Which roles besides admin: member, child, guest…?
- After a separation, who keeps the shared items?
