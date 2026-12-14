---
name: decoupage
description: Étapes 2 à 5 du workflow. Découper un sujet cadré en tickets Linear (et décider s'il faut un ADR), les faire relire, les corriger, puis les passer en Todo sur accord. À utiliser après un cadrage, quand l'humain veut passer aux tickets.
---

# Découpage

Les tickets suivent [`ticketing.md`](ticketing.md), à côté de ce fichier. Linear : équipe **NAV** (Navigator), projet **Navigator**.

## 1 · Proposer le découpage (terminal)

- **ADR ?** Seulement si une décision d'architecture durable est prise (avis du `tech-lead`). Pas d'ADR pour en avoir :
  dire pourquoi il en faut un, ou pourquoi non.
- **Le découpage** en tableau : titre, objectif (une phrase), fonctionnel ou technique, parent,
  labels, priorité proposée.
- Un edge case = un ticket. Les sous-tickets techniques (front, microservice, orchestrateur…) sont
  des sous-tickets Linear du ticket fonctionnel.
- Une API (HTTP, MCP) créée ou modifiée l'est dans le même ticket chez le service qui l'expose et
  chez ses appelants.

L'humain valide ou corrige. **Rien n'est créé dans Linear avant sa validation.**

## 2 · Écrire les tickets (Linear, Backlog)

Une fois le découpage validé, créer chaque ticket en **Backlog** avec son contenu complet :
contexte, objectif, remarques si besoin, critères d'acceptance (2 max), exemples (3 max), et ses
labels (`ticketing.md`).

## 3 · Relecture

Lancer en parallèle `product-owner` (angle fonctionnel) et `tech-lead` (angle technique) sur les
tickets créés, puis présenter leurs remarques à l'humain avec les tiennes. Corriger les tickets selon ses décisions. Boucler tant qu'il le demande.

## 4 · Todo

Passer en **Todo** uniquement les tickets que l'humain déclare prêts.
