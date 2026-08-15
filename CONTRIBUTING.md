# Contribuer à NubiOSINT

Le projet en est à ses tout débuts (V1). Quelques règles simples :

- Un crate = une responsabilité (voir `docs/architecture.md`).
- Toute nouvelle relation/entité doit rester traçable jusqu'à une
  observation (`crates/evidence`).
- Pas de nouveau collector actif/intrusif sans discussion préalable
  (voir `SECURITY.md`).
- Tests attendus dans `tests/<module>/` pour toute nouvelle logique de
  parsing, normalisation ou corrélation.
