# Budget

> Functional spec of this theme. Read before working on it; its shared vocabulary (person, item, admin, share) is in [families-and-sharing.md](families-and-sharing.md).

## Vision

Know where you stand and what's coming, without connecting your bank. Simple and effective.

## Definitions

| Term | Definition |
| --- | --- |
| Account | A bank account, tracked in Navigator without any banking API. |
| Transaction | An income or an expense on an account. |
| Category | A kind of spending: groceries, leisure, housing… |
| Budget | An amount planned per category, per period. |
| Recurring charge | An expense that comes back regularly: rent, energy, subscriptions… |
| Forecast | The expected state of an account or a budget, from budgets and recurring charges. |

## Scope

- Track accounts without depending on banking APIs.
- Plan budgets: groceries, leisure, and so on.
- Track recurring charges.

## AI feature

**Expense optimization**: analyzes spending and gives advice to reduce it. Built inside this theme,
before the [assistant](assistant.md).

## Open questions

- How do transactions come in: manual entry, file import (CSV, OFX)?
- Is the need tracking actuals, forecasting, or both?
