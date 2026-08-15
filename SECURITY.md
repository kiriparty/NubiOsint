# Politique de sécurité — NubiOSINT

NubiOSINT est un outil d'**analyse de données publiques**, pas un outil
d'intrusion. Les principes suivants sont non négociables pour ce projet :

- Aucune tentative de contournement d'authentification.
- Aucune exploitation automatique de vulnérabilités.
- Respect des limites de taux et des conditions d'utilisation des services
  interrogés (rate limiting, timeouts, parallélisme limité côté client).
- Collecte **passive** par défaut : les collectors n'interagissent qu'avec
  des sources publiques (DNS, RDAP, Certificate Transparency).
- Aucun stockage de secrets (clés API, identifiants) dans le dépôt ou les
  investigations exportées.
- Les rapports exportés doivent pouvoir être anonymisés avant partage.
- Journalisation (`tracing`) des requêtes sortantes pour audit.

## Signaler une vulnérabilité

Merci d'ouvrir une issue privée (GitHub Security Advisories) plutôt qu'une
issue publique pour toute faille de sécurité concernant le projet lui-même
(et non les cibles scannées).
