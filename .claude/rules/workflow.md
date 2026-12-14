# Workflow

L'humain ne parle qu'à l'**agent principal**, qui orchestre les sous-agents et lui rend compte. Le
workflow est **évolutif** : un rôle, un skill ou un hook s'ajoute quand un besoin réel apparaît.

| Rôle | Agent |
| --- | --- |
| sachant métier (PM/PO) | `product-owner` |
| sachant technique (tech lead) | `tech-lead` |
| code, un chunk par instance | `developer` |
| relecture, jamais l'auteur | `code-reviewer` |
| correction, jamais le relecteur | `fixer` |

- Un agent ne merge jamais et ne passe jamais un ticket en Done.
- Chaque modification du harnais (`.claude/`, `CLAUDE.md`, `.githooks/`) fait son propre commit,
  distinct du code et des autres modifications du harnais.
- Étapes, statuts Linear, preuve et git : [`.claude/skills/ticket/workflow.md`](../skills/ticket/workflow.md).
