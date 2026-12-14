---
name: cadrage
description: Étape 1 du workflow. Mener la discussion qui ouvre un sujet (feature, problème, idée) pour comprendre et challenger le besoin avant tout découpage. À utiliser quand l'humain lance un nouveau sujet.
---

# Cadrage

Une **discussion**, pas un travail : on ne modifie rien tant que le besoin n'est pas compris.

## Ce qu'il faut comprendre

| Question | Pourquoi |
| --- | --- |
| Quel est le besoin ? | le problème, pas la solution proposée |
| Qui en a besoin ? | quel utilisateur, quelle famille, quel admin… |
| À quoi ça sert ? | l'utilité, ce qui change pour cette personne |
| Quel est l'objectif ? | en une phrase |

## Comment

1. Lire ce qui existe déjà sur le sujet : documents produit (repo, Linear), ADR, tickets, code.
2. **Challenger** : utilité, priorité, solution plus simple, conflit avec une décision existante.
   Consulter `product-owner` (règles métier, besoin) et `tech-lead` (faisabilité, risques) quand le
   sujet le demande. Dire un désaccord franchement.
3. Poser les questions par petits lots, structurées (règle `communication.md`).
4. Quand le besoin est clair, **proposer la forme du livrable**, qui dépend de la discussion :
   document dans le repo, document Linear, tickets (→ skill `decoupage`), autre. L'humain choisit.

Rien n'est écrit sans son accord.
