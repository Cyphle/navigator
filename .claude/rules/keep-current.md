# Un écrit est à jour, ou il est remonté

Une information écrite qui n'est plus vraie est une **indirection fausse** : un humain ou un agent la
suit, et elle l'emmène au mauvais endroit, avec des conséquences qui peuvent être graves. Cela vaut
pour tout ce qui est écrit : `CLAUDE.md`, règles, docs, README, ADR, commentaires de code, noms, tests
qui prétendent garder quelque chose.

- **Un changement met à jour, dans le même tour, tout écrit qu'il rend faux.**
- **Un écrit faux ou périmé qu'on croise est remonté**, même hors du périmètre de la tâche : on dit
  à l'auteur ce qui est faux et pourquoi. Il décide de la correction.
- **Un test qui passe sans rien vérifier** (dossier absent, liste vide) est un écrit faux : son vert
  affirme une garantie qui n'existe pas.
