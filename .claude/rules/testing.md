# Tests — quatre niveaux

Chaque niveau a son rôle et sa dose. On ne re-teste pas à un niveau ce qu'un autre couvre déjà.

## Tests unitaires

- **Un seul test par fonction.**
- Exception : un **morceau d'algorithme complexe** (un calcul, par exemple) a droit à plusieurs tests.
- **Pas de test unitaire** pour les mappers, getters et setters.

## Tests d'intégration

- Ils testent les **connexions aux effets de bord** : par exemple les fonctions d'accès à la base qui
  contiennent du SQL.
- Ce sont des tests longs, donc on ne couvre pas tous les cas : **2 tests maximum par fonction**.

## Tests de domaine

- Ils traversent **un use case métier en boîte noire**.
- Ce sont les **tests d'acceptance** : ils couvrent **tous les cas métier et les edge cases métier**.

## Tests de comportement

- Ils traversent **toute la pile** : la couche API, et la base de données en testcontainer
  (localstack pour les services cloud).
- **Peu nombreux** : uniquement le **scénario nominal**.
- Ce sont des tests longs. Pour l'instant, le hook de pre-push les lance avec tous les autres ;
  le pipeline d'intégration reste à définir.

## Front

- Dans le front web, les tests sont **plutôt unitaires**.
- Un **test d'intégration** peut jouer un parcours dans un vrai navigateur (Playwright). Il ne
  s'écrit que si le scénario fait sens, après discussion avec l'humain.

## Emplacement dans un chunk Rust

- **Unitaires** : dans le fichier testé, en `#[cfg(test)] mod tests`.
- **Intégration** : `tests/integration/`.
- **Domaine** : `tests/domain/`.
- **Comportement** : `tests/behavior/`.
