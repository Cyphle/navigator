# Navigator

**L'assistant qui aide à naviguer dans sa vie.** Navigator aide à gérer son agenda, ses courses, ses
todo lists et bien d'autres choses, au niveau personnel comme au niveau de sa ou ses familles.

## Les chunks

Le repo est une **collection de chunks indépendants** : chacun a ses propres dépendances, sa config
et ses outils, et **aucun code n'est partagé** entre eux. Un chunk doit pouvoir partir dans un repo
séparé par un simple copier-coller.

L'architecture n'est pas encore arrêtée (un ticket d'architecture la tranchera). Les grandes lignes :

| Brique | Rôle |
|---|---|
| front web | application web |
| website | site marketing |
| gateway | seul point d'entrée public ; sessions et authentification |
| Keycloak | identity provider |
| microservices | le back, découpé en services qui exposent des API / MCP à l'orchestrateur |
| orchestrateur | le cœur de Navigator : appelle les fonctions des microservices |
| infra | l'infrastructure commune |

Technos : Rust pour une partie des services, d'autres technos là où elles s'imposent (Python pour un
RAG, par exemple).

## Steering

- **Langue** : français pour les échanges et les docs, anglais dans le code.
- **Commandes** : `mise run <chunk>:<action>` (`mise tasks` pour la liste). Aucune task ne traverse
  deux chunks, sauf `infra:*`, qui démarre l'infra locale commune à tous.
- **Tickets** : dans Linear, équipe Navigator (`NAV`), projet Navigator. Aucun fichier du repo ne
  cite un ticket.
- **Workflow** : un sujet → skill `cadrage` ; des tickets → `decoupage` ; un ticket → `ticket`.
  Rôles et interdits : `.claude/rules/workflow.md`.
- **Règles détaillées** : `.claude/rules/`.
