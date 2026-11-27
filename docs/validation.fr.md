# Validation de qbpg-monitor 0.1.0-alpha.1

La révision testée est `fbaf4a1`. Les archives de distribution ciblent Linux GNU x86_64 et ARM64. Un binaire musl x86_64 distinct a servi aux essais sur le PC de développement.

## Tests

| Environnement | Résultat |
| --- | --- |
| Ubuntu 24.04 LTS x86_64, GitHub Actions | Formatage, Clippy strict, 7 tests Rust, build release, contrôles JSON/TOML et terminal PTY, création et extraction du DEB |
| Ubuntu 24.04 LTS ARM64, GitHub Actions | Même suite sur runner ARM64 natif |
| Alpine 3.23.8 x86_64, QEMU sur Windows 11 | 7 tests Rust, démarrage plein écran en français, JSON, diagnostic des sources, session de 120 s et restauration du terminal |

Les tests PTY couvrent la navigation en français, le redimensionnement, l’arrêt avec Q, SIGTERM et la restauration des attributs du terminal. Les tests Rust couvrent notamment les tailles de 1×1 à 140×44, la parité des catalogues, le TOML invalide, les lignes CPU malformées et la neutralisation des caractères de contrôle. Les essais Alpine couvrent aussi un environnement sans systemd et sans PSI mémoire. [Exécution GitHub Actions](https://github.com/qbpg/qbpg-monitor/actions/runs/46041824952)

## Mesures comparatives

Ubuntu 24.04.5 LTS x86_64 sous GitHub Actions, terminal 120×35, actualisation demandée de 1 000 ms, environ 60 secondes par programme. Le CPU est exprimé en pourcentage d’un cœur. Le maximum est calculé sur les échantillons de 250 ms. Le premier affichage mesure le premier octet émis par le programme. Les versions comparées sont btop 1.3.0 et htop 3.3.0.

| Programme | CPU moyen | CPU maximal échantillonné | RSS moyenne | RSS maximale échantillonnée | Premier affichage |
| --- | ---: | ---: | ---: | ---: | ---: |
| qbpg-monitor | 0,23 % | 4,00 % | 4,51 Mio | 4,54 Mio | 4,16 ms |
| btop | 0,27 % | 7,98 % | 6,79 Mio | 6,80 Mio | 6,68 ms |
| htop | 0,70 % | 7,78 % | 4,71 Mio | 4,72 Mio | 279,59 ms |

Le RSS de qbpg-monitor était inférieur à celui de btop sur cet essai. Les interfaces collectent des métriques différentes et le premier octet dépend aussi de l’ordonnancement du runner. Les mesures sous charge, la latence des interactions et la stabilité de longue durée restent à caractériser. [Données brutes](../screenshots/benchmark.json) · [Script de mesure](../benches/terminal.py)

## Audit

`cargo audit` a terminé avec un code de sortie zéro et trois avertissements informatifs RustSec sur les dépendances transitives de Ratatui. `paste` est sans maintenance et deux avis concernent la sûreté mémoire de `lru`. La mise à niveau de ces dépendances est un jalon avant la version stable. [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436) · [RUSTSEC-2026-0002](https://rustsec.org/advisories/RUSTSEC-2026-0002) · [RUSTSEC-2026-0253](https://rustsec.org/advisories/RUSTSEC-2026-0253)

## Limites de validation

La distribution Debian a été empaquetée et vérifiée par extraction sur Ubuntu. Les pilotes GPU physiques, les intégrations nécessitant des droits particuliers, WSL2 et les autres distributions de la feuille de route restent à valider. Le premier jalon est une prérelease. [Feuille de route](../ROADMAP.md)

## Distribution

Les quatre fichiers publics ont été téléchargés et comparés au manifeste officiel. Les deux binaires des archives ont été vérifiés au format ELF x86_64 et ARM64. [Prérelease](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.1) · [Manifeste SHA-256](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.1/SHA256SUMS)

La capture et la démo ont été enregistrées sur l’exécutable de la même révision dans une VM Alpine isolée. [Capture alpha.1](https://github.com/qbpg/qbpg-monitor/blob/1201615/screenshots/overview.png) · [Démo alpha.1](https://github.com/qbpg/qbpg-monitor/blob/1201615/screenshots/demo.gif)
