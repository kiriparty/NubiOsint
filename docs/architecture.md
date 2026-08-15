# Architecture

Voir le README pour le schéma général :

Tauri (desktop) → Tauri Commands → NubiOSINT Core → {Collectors, Correlation, Storage}

- `core` orchestre les collectors, le moteur de corrélation, le stockage et
  le reporting.
- `collectors/*` produisent des `Observation`s brutes.
- `correlation` transforme les observations en `Entity` / `Relationship`.
- `storage` persiste tout ça en SQLite (migration possible vers Neo4j plus
  tard).
- `evidence` garde la provenance de chaque donnée.
- `reporting` exporte en JSON / GraphML / HTML.

(À détailler au fur et à mesure de l'implémentation.)
