# Le workflow en détail

## Les étapes

| Étape | Qui | Statut Linear | Outil |
| --- | --- | --- | --- |
| 1 · Cadrage | humain + agent, `product-owner`, `tech-lead` | — | skill `cadrage` |
| 2 · Découpage validé en terminal, tickets écrits dans Linear | agent | Backlog | skill `decoupage` |
| 3–4 · Relecture, challenge, corrections | humain, `product-owner`, `tech-lead` | Backlog | skill `decoupage` |
| 5 · Prêts, sur accord explicite | agent | Todo | skill `decoupage` |
| 6 · Développement, un ticket à la fois | `developer` × chunk | In Progress | skill `ticket` |
| 7 · Revue et corrections, en boucle, puis PR prête | `code-reviewer`, `fixer` | To Review | skill `ticket` |
| 8 · Revue humaine et merge | **humain** | Done | — |
| 9 · Déploiement | humain | — | — |

## La preuve avant To Review

Un ticket ne passe en To Review que si un test automatique, lancé en local, prouve qu'il est fait.

| Le ticket touche | Preuve |
| --- | --- |
| le front web | tests unitaires |
| un service seul | si nécessaire, un test de bout en bout de l'API jusqu'à la base |

Un test lourd (Playwright, e2e) ne s'écrit que si un scénario fait sens : on en
discute avec l'humain, jamais par défaut.

## Git : trunk based, par PR

- `main` est le tronc. Une branche **courte** par ticket (`nav-42-<slug>`), une PR vers `main`.
- Avant chaque push, le hook git `.githooks/pre-push` (activé par `git config core.hooksPath
  .githooks`) lance tous les tests de tous les chunks (tasks `<chunk>:test*`). S'il
  bloque le push, un `fixer` corrige ce qui casse, puis on repousse.
