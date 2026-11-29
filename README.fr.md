<img src="docs/logo.svg" width="72" alt="Logo de qbpg-monitor">

# qbpg-monitor

[Read in English](README.md) · [Télécharger](https://github.com/qbpg/qbpg-monitor/releases) · [Notes de version](CHANGELOG.md)

[![Tests Linux](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml/badge.svg)](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml)
[![Version](https://img.shields.io/badge/version-0.1.0--alpha.4-A855F7)](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.4)
[![Licence](https://img.shields.io/badge/licence-GPL--3.0-blue)](LICENSE)

qbpg-monitor est un moniteur système Linux qui s’utilise dans le terminal. Suivez l’utilisation des ressources en direct, examinez les processus et recherchez des entrées dans le journal systemd local.

- **Mesures système** pour le processeur, la mémoire, les disques, le réseau, le GPU et le matériel. Les intégrations systemd et conteneurs sont facultatives.
- **Diagnostics** pour comprendre les dépassements prolongés de seuils. La commande `qbpg-monitor --doctor` vérifie l’environnement local.
- **Interface** disponible en français et en anglais, avec une fréquence d’actualisation réglable et une vue d’ensemble compacte qui utilise le thème Purple par défaut.

Les mesures disponibles dépendent des interfaces Linux, des permissions et des outils installés.

![Vue d’ensemble de qbpg-monitor en cours d’exécution dans Alpine Linux](screenshots/overview.png)

[Démo en terminal](screenshots/demo.gif) · [Capture des réglages de thème](screenshots/settings.png)

## Installation sous Linux

**Sous Linux x86_64 ou ARM64**, choisissez l’archive ou le paquet Debian correspondant sur la [page des versions](https://github.com/qbpg/qbpg-monitor/releases). Téléchargez aussi `SHA256SUMS` et exécutez `sha256sum --ignore-missing -c SHA256SUMS` dans le dossier de téléchargement.

L’exemple ci-dessous utilise l’archive x86_64. Sur ARM64, utilisez le fichier qui se termine par `aarch64-unknown-linux-gnu.tar.gz`.

```sh
tar -xzf qbpg-monitor-0.1.0-alpha.4-x86_64-unknown-linux-gnu.tar.gz
install -Dm755 qbpg-monitor "$HOME/.local/bin/qbpg-monitor"
"$HOME/.local/bin/qbpg-monitor" --lang fr
```

Pour un paquet Debian, exécutez `sudo apt install ./qbpg-monitor_0.1.0-alpha.4_amd64.deb` (utilisez `arm64` sur ARM64).

Pour compiler depuis les sources, installez Rust stable, Cargo et un éditeur de liens C, puis lancez ces commandes depuis le dépôt.

```sh
cargo install --locked --path .
qbpg-monitor --lang fr
```

Pour désinstaller, exécutez `cargo uninstall qbpg-monitor`, `sudo apt remove qbpg-monitor` ou supprimez `~/.local/bin/qbpg-monitor` selon la méthode utilisée.

## Raccourcis clavier

| Touches | Action |
| --- | --- |
| Tab / Maj+Tab | Changer de vue |
| ↑ / ↓, Entrée | Sélectionner une ligne et ouvrir les détails |
| /, Échap | Filtrer les lignes et effacer le filtre |
| F1, F2, F3 | Aide, Paramètres, Journaux |
| Q | Quitter |

## Thèmes et paramètres

Ouvrez les paramètres avec **F2**. Modifiez le thème ou le style des panneaux avec **← / →**. Les thèmes incluent Patrol, Purple, AMOLED, Midnight, Ocean, Ember, Graphite, Monochrome, High Contrast et Custom. Les panneaux peuvent être arrondis, carrés ou minimalistes.

Pour utiliser vos propres couleurs, sélectionnez le fond, l’accent ou le texte personnalisé, appuyez sur **Entrée**, saisissez une valeur comme `#31D6B0`, puis validez avec **Entrée**. La modification active le thème Custom. Appuyez sur **S** pour enregistrer. L’écran permet aussi de régler la largeur des panneaux, l’actualisation, la langue, la souris et les seuils.

## Options en ligne de commande

```sh
qbpg-monitor --config
qbpg-monitor --theme purple --lang fr
qbpg-monitor --json --refresh 1000
qbpg-monitor --doctor
```

Le fichier TOML se trouve dans `$XDG_CONFIG_HOME/qbpg-monitor/config.toml` ou, par défaut, dans `~/.config/qbpg-monitor/config.toml`.

## Journal systemd

Ouvrez Journaux avec **F3**. **L** alterne entre tous les niveaux, les avertissements et erreurs, et les erreurs seules. **/** recherche dans le texte, l’heure ou le nom de l’unité. **P** met en pause ou reprend l’actualisation. **E** exporte les entrées filtrées vers un fichier texte local. La vue nécessite l’accès au journal systemd. Les exports sont créés dans `$XDG_DATA_HOME/qbpg-monitor` ou `~/.local/share/qbpg-monitor`.

[Rapport de validation de l’alpha.1](docs/validation.fr.md) · [Feuille de route](ROADMAP.md) · [Sécurité](SECURITY.md) · [Contribuer](CONTRIBUTING.md)
