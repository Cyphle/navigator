---
name: ticket
description: Étapes 6 et 7 du workflow. Développer un ticket Linear en Todo jusqu'à une PR prête pour la revue humaine. Développeurs par chunk, puis boucle revue (code-reviewer) / correction (fixer). À utiliser quand l'humain lance un ticket (ex. « lance NAV-42 »).
---

# Ticket

Un ticket à la fois. Étapes, preuve et git : [`workflow.md`](workflow.md), à côté de ce fichier.

## 1 · Démarrer

1. Lire le ticket, ses sous-tickets et son parent dans Linear.
2. Vérifier qu'il est en **Todo** et qu'aucun autre ticket n'est In Progress. Sinon, le dire et
   s'arrêter.
3. Créer la branche `nav-<n>-<slug>` depuis `main` dans un worktree dédié
   (`git worktree add`), puis `mise run <chunk>:install` pour chaque chunk (le hook de pre-push
   teste tous les chunks). Passer le ticket en **In Progress**.

## 2 · Développer

Un `developer` par chunk touché, dans ce worktree, avec : le ticket, son chunk, la preuve attendue.
Les chunks sans dépendance entre eux se font en parallèle ; sinon dans l'ordre des dépendances
(ex. microservice, puis orchestrateur, puis front).

Quand un developer a fini, commiter sa part : un commit par chunk, en anglais, préfixé `NAV-<n>`.

Un developer bloqué (preuve impossible…) : remonter à l'humain, qui décide.

## 3 · Revue et corrections

Boucle, jusqu'à une revue sans bloquant :

1. Un `code-reviewer` relit `git diff main...<branche>`.
2. S'il y a des bloquants : un `fixer` (jamais ce relecteur) les corrige ; commiter sa correction.
3. Une **nouvelle** instance de `code-reviewer` relit le résultat.

Au-delà de 3 tours, s'arrêter et remonter le désaccord à l'humain.

## 4 · PR

1. Vérifier soi-même la preuve et les checks des chunks touchés ; si une API a changé, que ses
   appelants ont suivi.
2. Pousser la branche. Le hook de pre-push lance tous les tests ; s'il bloque, un `fixer` corrige,
   puis nouvelle revue de la correction. S'il bloque faute de task de test ou parce que `mise`
   échoue, remonter à l'humain.
3. Ouvrir la PR vers `main` : titre `NAV-<n> <titre>`, corps = objectif, ce qui change, la preuve,
   les points à regarder.
4. Passer le ticket en **To Review**, y lier la PR. Rendre compte à l'humain.

Jamais de merge, jamais de passage en Done : c'est l'humain. Après son merge, supprimer le worktree.
