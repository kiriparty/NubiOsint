# NubiOSINT

Framework OSINT passif open-source, écrit en Rust, pour collecter, normaliser,
corréler et visualiser des informations issues de sources publiques.

> Entrée : `example.com`
> Sortie : un graphe d'entités et de relations, chacune traçable jusqu'à
> l'observation qui la justifie.

## Statut

🚧 V1 en cours de construction. Voir `docs/` pour l'architecture et le
modèle de données.

## Philosophie

    Collect → Normalize → Correlate → Verify → Visualize

Chaque relation du graphe doit être traçable jusqu'à une observation
(source, horodatage, niveau de confiance).

## Structure du dépôt

- `apps/cli` — CLI (`nubiosint scan`, `nubiosint graph`, ...)
- `apps/desktop` — application Tauri (à venir)
- `crates/model` — modèle de données (Entity, Relationship, Observation)
- `crates/core` — orchestration
- `crates/collectors/{dns,rdap,certificates}` — collecteurs passifs
- `crates/correlation` — moteur de corrélation
- `crates/storage` — persistance SQLite
- `crates/evidence` — gestion des preuves/provenance
- `crates/reporting` — export JSON / GraphML / HTML
- `frontend/` — interface Tauri (React + Cytoscape.js, à venir)
- `docs/` — architecture, modèle de données, threat model

## Démarrage

```bash
cargo build
cargo run -p nubiosint-cli -- scan example.com
```

## Sécurité

Voir [SECURITY.md](./SECURITY.md). Ce projet est positionné comme un outil
d'analyse de données publiques, pas comme un outil d'intrusion.

## Licence

MIT — voir [LICENSE](./LICENSE).
