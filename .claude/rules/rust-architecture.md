---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Architecture d'un chunk Rust — hexagonale, découpée en bounded contexts (DDD)

S'applique à chaque chunk écrit en Rust (un microservice, par exemple). Un chunk dans une autre
techno (Python…) aura sa propre règle, à écrire avec lui.

```
<chunk>/
├── config/                      # configuration YAML
│   ├── config.yml               # profil par défaut : "prod"
│   └── config-<profil>.yml      # surcharge config.yml quand un autre profil est actif
├── migrations/                  # fichiers SQL de migration de la base
└── src/
    ├── main.rs                  # point de lancement de l'application
    ├── config/                  # uniquement du Rust : actix, connexions aux bases, lecture des
    │                            # fichiers de config, config de sécurité… Peut exposer des fonctions
    │                            # qui fournissent des objets (ex. le pool de connexions)
    ├── boundedcontexts/
    │   ├── sharedkernel/        # structures et fonctions partagées, très génériques uniquement
    │   └── <contexte>/
    │       ├── domain/          # structures et fonctions métier, traits (ports). Aucun import d'infra
    │       ├── usecases/        # un fichier par use case : l'orchestration domaine ↔ infra
    │       ├── infra/           # effets de bord : HTTP, messaging, base de données…
    │       │   ├── repositories/  # accès aux bases + structures stockées (`…Entity`)
    │       │   └── http/          # endpoints + DTO (`…View` pour ce qui part au client)
    │       └── config/          # config propre au contexte, si besoin
    ├── security/                # middlewares (token checker), endpoints (info),
    │                            # helpers (introspection du jeton). Sa config est dans src/config/
    ├── technical/               # observabilité, endpoints techniques (/health, /liveness…).
    │                            # Sa config est dans src/config/
    └── testing/                 # aides aux tests : fixtures, factories d'objets de test…
```

## Configuration

- Sans profil, on est en **prod** : seul `config/config.yml` est lu.
- Avec un profil `<profil>`, `config/config-<profil>.yml` est lu **par-dessus** `config.yml`.

## Bounded contexts

- Chaque contexte métier a son dossier sous `src/boundedcontexts/`.
- **Deux contextes ne communiquent qu'à travers des traits**, jamais par import direct. **C'est
  l'appelé qui expose son contrat** : il déclare le trait, l'appelant en dépend.
- Le **shared kernel** (`boundedcontexts/sharedkernel/`) ne contient que du très générique
  (`uuid_parser`, `uuid_generator`). Un concept métier n'y a pas sa place.

## Les couches d'un contexte

- **`domain/`** — les structures métier et les fonctions métier qui s'appliquent dessus. **Aucun
  import venant de l'infrastructure.** Quand le domaine a besoin d'un effet de bord (stockage,
  appel externe), il **déclare le trait** ; l'infra l'implémente.
- **`infra/`** — tout ce qui fait un effet de bord : appels et endpoints HTTP, messaging, accès base…
  - **`repositories/`** — les accès aux bases et les structures stockées. Struct suffixée **`Entity`**,
    fichier suffixé **`_entity`** (`CalendarEntity` dans `calendar_entity.rs`). La table, elle,
    ne prend pas le suffixe.
  - **`http/`** — les endpoints et leurs DTO. Ce qui est envoyé au client est suffixé **`View`**, son
    fichier **`_view`** (`CalendarView` dans `calendar_view.rs`).
- **`usecases/`** — **un fichier par use case**. Un use case orchestre le domaine et l'infra ; il ne
  porte **pas** l'intelligence métier. C'est là que sont appelés les mappings d'une couche à l'autre
  (http ↔ domaine ↔ repository). **Très peu, voire aucune, structure de données propre à cette
  couche.**
  - Nom du fichier : **verbe à l'infinitif + objet explicite + `_use_case`** —
    `create_user_account_use_case.rs`.
- **`config/`** — seulement si le contexte a une configuration qui lui est propre.

## Tests

- `src/testing/` est visible des tests unitaires **et** des tests d'intégration de `tests/` : il n'est
  donc pas réservé à `#[cfg(test)]`.

## Règles de code

- **Un fichier `mod` par dossier**, importé là où il faut : chaque dossier est un package
  exportable.
- **Fonctionnel au maximum**, mais avec de l'**encapsulation** : la visibilité des structures et des
  fonctions est réglée au plus juste (`pub(crate)`, `pub(super)`, privé), pour que rien ne fuie.
- **Plus de fichiers, plus courts**, plutôt que de gros fichiers.
- **Nommage très fonctionnel** : un nom dit ce que la chose fait ou est dans le métier, pas la
  couche technique à laquelle elle appartient.
