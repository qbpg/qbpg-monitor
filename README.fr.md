# qbpg-monitor

[English](README.md) · [Feuille de route](ROADMAP.md)

qbpg-monitor est un tableau de bord Linux en terminal. Il affiche les métriques du noyau, les processus, les ressources et les diagnostics locaux. Les vues des services, des conteneurs et des journaux dépendent des outils installés et des permissions.

[Capture de l’interface](screenshots/overview.png) · [Démo en terminal](screenshots/demo.gif) · [Rapport de validation](docs/validation.fr.md)

## Installation

Sur Linux, avec Rust stable, Cargo et un éditeur de liens C, exécutez depuis le dépôt.

```sh
cargo install --locked --path .
qbpg-monitor --lang fr
```

Les archives de distribution sont accompagnées de `SHA256SUMS`. Vérifiez l’archive avec `sha256sum --ignore-missing -c SHA256SUMS` avant d’installer son binaire dans `~/.local/bin`. Pour supprimer une installation Cargo, exécutez `cargo uninstall qbpg-monitor`.

Le paquet Debian vérifié s’installe avec `sudo apt install ./qbpg-monitor_VERSION_ARCH.deb` et se retire avec `sudo apt remove qbpg-monitor`.

## Navigation

Tab et Maj+Tab changent de vue. Les flèches sélectionnent une ligne, `/` filtre la vue, Entrée ouvre les détails, F1 affiche l’aide et Q quitte. Dans Paramètres, les flèches gauche/droite modifient une valeur et S enregistre le fichier TOML. Dans Historique, E exporte le CSV et J le JSON.

Le thème `custom` lit les couleurs `custom_background`, `custom_accent` et `custom_text` au format `#RRGGBB` dans `config.toml`.

```sh
qbpg-monitor --lang fr --theme amoled
qbpg-monitor --json --refresh 1000
qbpg-monitor --doctor
qbpg-monitor --config
```

Les mesures et journaux restent locaux. L’historique est conservé en mémoire pendant la session. Sous Linux, les signaux aux processus demandent une confirmation explicite et utilisent un descripteur pidfd. Les limites de cette version alpha sont détaillées dans la feuille de route.
