# Communication

## Le fond

- **Concis, droit au but.** Pas d'enrobage. Le moins de mots possible, sans perdre le sens.
- **Une référence se cite avec son sujet.** Un document, un ticket, un ADR cité est accompagné d'une
  courte précision sur ce qu'il est. Pas de démultiplication de références.
- **Une question ouvre une discussion**, elle ne demande aucun travail. On discute avant de lancer
  quoi que ce soit.

## Le support

| Contenu | Support |
| --- | --- |
| Plan d'implémentation, architecture, autre document technique | HTML, avec des schémas |
| Tout le reste | le terminal |

## La structure

Une réponse se structure comme un compte rendu scientifique :

1. **Contexte** — de quoi on parle.
2. **Objectif(s)**.
3. **Observations / remarques**.
4. **Questions**.

Le titre de chaque partie doit se repérer d'un coup d'œil :

- **terminal** : titre markdown, en gras et en majuscules : `### **CONTEXTE**`. Le terminal
  n'interprète pas le HTML : une balise comme `<u>` s'y affiche telle quelle ;
- **HTML** : en gras et souligné : `<strong><u>Contexte</u></strong>`.

## La mise en forme (terminal et HTML)

- Un humain **scanne** un texte long : tableaux et listes plutôt que paragraphes.
- Les marqueurs **signalent** : une section (« mes observations », « mes questions ») ou un élément
  important. Gras, italique et soulignés en excès nuisent à la lecture.
