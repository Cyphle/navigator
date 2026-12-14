# Tickets

Les tickets vivent dans Linear. Le but : construire le logiciel **pas à pas, par petites PR**, avec
une solution **organique et évolutive**.

## Le titre

Un ticket qui ne fait qu'ajouter un test Playwright est préfixé : `[Playwright] <titre>`.

## Le contenu d'un ticket

Court et clair :

| Section | Contrainte |
| --- | --- |
| Contexte | — |
| Objectif | **une phrase** |
| Remarques | si nécessaire |
| Critères d'acceptance | **2 maximum** |
| Exemples | **3 maximum** |

Au-delà de ces limites, le ticket est sûrement trop gros : on le découpe.

## Le périmètre

- **Un ticket = une règle métier ou un requirement technique.** S'il y en a plus, on découpe.
- **Un edge case = un ticket.** Un requirement fonctionnel qui a des edge cases donne un ticket par
  edge case.
- **Fonctionnel avant tout** : on maximise les tickets testables et démontrables. On ne sépare pas
  front et back dans des tickets distincts.
- **Sous-tickets techniques** : un ticket fonctionnel peut se découper en sous-tickets techniques
  (front, microservice, orchestrateur…). Ce sont des **sous-tickets Linear** du ticket fonctionnel parent.

## Les labels

Chaque ticket porte des labels Linear qui disent sur quoi il porte :

- **`Contexte`, d'abord** : un label par bounded context, créé au fur et à mesure ;
- **`Technique`, si besoin** : `security`, `infra`… ;
- **`Epic`** : un label par groupe de tickets (créer le groupe et le label s'ils n'existent pas).

Un label (ou un groupe) se crée **dans la team NAV**, jamais au niveau de l'espace de travail : un
label d'espace apparaît dans toutes les teams.

## Le challenge

Un ticket se challenge : **fonctionnellement, techniquement, et sa priorité**.
