<img src="docs/logo.svg" width="72" alt="Logo de qbpg-monitor">

# qbpg OS

[Read in English](README.md) · [Télécharger](https://github.com/qbpg/qbpg-monitor/releases) · [Notes de version](CHANGELOG.md)

[![Tests Linux](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml/badge.svg)](https://github.com/qbpg/qbpg-monitor/actions/workflows/linux.yml)
[![Version](https://img.shields.io/badge/version-0.1.0--alpha.6-A855F7)](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.6)
[![Licence](https://img.shields.io/badge/licence-GPL--3.0-blue)](LICENSE)

qbpg OS (qbpg-monitor) est un moniteur système Linux qui s’utilise dans le terminal. Suivez l’utilisation des ressources en direct, examinez les processus et recherchez des entrées dans le journal systemd local.

- **Mesures système** pour le processeur, la mémoire, les disques, le réseau, le GPU et le matériel. Les intégrations systemd et conteneurs sont facultatives.
- **Diagnostics** pour comprendre les dépassements prolongés de seuils. La commande `qbpg --doctor` vérifie l’environnement local.
- **Interface** disponible en français et en anglais, avec une fréquence d’actualisation réglable et une vue d’ensemble compacte qui utilise le thème Purple par défaut.

Les mesures disponibles dépendent des interfaces Linux, des permissions et des outils installés.

![Vue d’ensemble de qbpg-monitor en cours d’exécution dans Alpine Linux](screenshots/overview.png)

[Démo en terminal](screenshots/demo.gif) · [Capture des réglages de thème](screenshots/settings.png)

## Installation sous Linux

La version actuelle est [**0.1.0-alpha.6**](https://github.com/qbpg/qbpg-monitor/releases/tag/v0.1.0-alpha.6), une préversion. Choisissez votre distribution et l’architecture de votre processeur ci-dessous. Chaque lien mène directement à un fichier publié dans la release.

| Distribution | Format | x86_64 / amd64 | ARM64 / aarch64 |
| --- | --- | --- | --- |
| <img src="https://cdn.simpleicons.org/cachyos/00BFA5" width="20" height="20" alt=""> CachyOS | `.tar.gz` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-x86_64-unknown-linux-gnu.tar.gz) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/archlinux/1793D1" width="20" height="20" alt=""> Arch Linux | `.tar.gz` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-x86_64-unknown-linux-gnu.tar.gz) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/ubuntu/E95420" width="20" height="20" alt=""> Ubuntu | `.deb` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_amd64.deb) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_arm64.deb) |
| <img src="https://cdn.simpleicons.org/debian/A81D33" width="20" height="20" alt=""> Debian | `.deb` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_amd64.deb) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_arm64.deb) |
| <img src="https://cdn.simpleicons.org/linuxmint/87CF3E" width="20" height="20" alt=""> Linux Mint / <img src="https://cdn.simpleicons.org/popos/48B9C7" width="20" height="20" alt=""> Pop!_OS | `.deb` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_amd64.deb) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor_0.1.0-alpha.6_arm64.deb) |
| <img src="https://cdn.simpleicons.org/manjaro/35BF5C" width="20" height="20" alt=""> Manjaro / <img src="https://cdn.simpleicons.org/endeavouros/7F7FFF" width="20" height="20" alt=""> EndeavourOS | `.tar.gz` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-x86_64-unknown-linux-gnu.tar.gz) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-aarch64-unknown-linux-gnu.tar.gz) |
| <img src="https://cdn.simpleicons.org/fedora/51A2DA" width="20" height="20" alt=""> Fedora / <img src="https://cdn.simpleicons.org/opensuse/73BA25" width="20" height="20" alt=""> openSUSE | `.tar.gz` | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-x86_64-unknown-linux-gnu.tar.gz) | [Télécharger](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/qbpg-monitor-0.1.0-alpha.6-aarch64-unknown-linux-gnu.tar.gz) |

La colonne ARM64 indique le binaire disponible ; elle ne signifie pas que chaque distribution propose une édition ARM64. Vérifiez votre architecture avec `uname -m` : `x86_64` correspond à un PC Intel/AMD 64 bits et `aarch64` à ARM64.

Ces binaires GNU/Linux utilisent glibc et sont compilés sous Ubuntu 24.04. Le tableau indique le format conseillé, sans garantir que chaque distribution a été testée. Les anciennes versions de glibc peuvent être incompatibles. Si une erreur `GLIBC_… not found` apparaît, compilez le programme depuis les sources sur votre système. Les archives publiées ne ciblent pas Alpine Linux (musl), Windows ou macOS.

### Vérifier le téléchargement

Téléchargez [SHA256SUMS](https://github.com/qbpg/qbpg-monitor/releases/download/v0.1.0-alpha.6/SHA256SUMS) dans le même dossier que le fichier choisi, puis exécutez :

```sh
sha256sum --ignore-missing -c SHA256SUMS
```

Vérifiez que le fichier téléchargé apparaît avec la mention `OK` avant de l’installer.

### CachyOS, Arch Linux et installation depuis une archive

Téléchargez le fichier `.tar.gz` correspondant à votre architecture. Cet exemple utilise x86_64 ; remplacez le nom du fichier par celui de l’archive ARM64 si nécessaire.

```sh
tar -xzf qbpg-monitor-0.1.0-alpha.6-x86_64-unknown-linux-gnu.tar.gz
sh install.sh
qbpg
```

Le programme d’installation utilise `/usr/local/bin` et demande sudo si nécessaire : les commandes sont disponibles dans les différents shells. Pour une installation utilisateur, lancez `sh install.sh --user` et ajoutez `~/.local/bin` au `PATH` de votre shell.

### Ubuntu, Debian et distributions dérivées de Debian

Téléchargez le fichier `.deb` correspondant à votre architecture, puis installez-le depuis votre dossier de téléchargement :

```sh
sudo apt install ./qbpg-monitor_0.1.0-alpha.6_amd64.deb
qbpg
```

Sur ARM64, utilisez `qbpg-monitor_0.1.0-alpha.6_arm64.deb`. APT vérifie les dépendances déclarées par le paquet avant l’installation.

### Compiler depuis les sources

Installez Rust stable, Cargo et un éditeur de liens C. Depuis une copie locale du dépôt, exécutez :

```sh
cargo install --locked --path .
qbpg --lang fr
```

### Désinstaller

- Archive : supprimez `qbpg`, `QBPG` et `qbpg-monitor` du dossier d’installation (`/usr/local/bin`, ou `~/.local/bin` avec `--user`).
- Paquet Debian : exécutez `sudo apt remove qbpg-monitor`.
- Cargo : exécutez `cargo uninstall qbpg-monitor`.

## Lancer qbpg OS

Après l’installation, tapez `qbpg` (ou `QBPG`) dans n’importe quel terminal Linux. L’accueil affiche `Language:`, avec **English** sélectionné par défaut et **Français** en dessous. Choisissez avec **Haut/Bas**, puis appuyez sur **Entrée**, ou attendez **cinq secondes** : la langue sélectionnée s’ouvre automatiquement. Sans intervention, English est choisi, même si la session précédente était en français.

Pour passer l’accueil, lancez `qbpg --lang en`, `qbpg --lang fr` ou `qbpg --dashboard`. Cette dernière commande utilise la langue enregistrée dans les paramètres. `qbpg-monitor` reste disponible pour les scripts existants. qbpg OS désigne cette application de terminal Linux ; elle ne démarre pas et ne remplace pas votre système d’exploitation.

### Afficher plusieurs panneaux ensemble

La vue générale affiche ensemble le processeur, la mémoire, le réseau et le stockage. Appuyez sur **F4** pour choisir la disposition : **Haut/Bas** sélectionne un panneau, **Espace** l’active ou le désactive, **S** enregistre et **Entrée** ferme le menu. Vous pouvez aussi ajouter les processus. Au moins un panneau reste actif. La disposition s’adapte à la largeur du terminal ; Haut/Bas fait défiler les listes réseau, stockage et processus. Les aides restent en bas et **F1** affiche plus de détails.

### Mettre à jour depuis le terminal

```sh
qbpg update
# Commandes équivalentes :
qbpg --update
qbpg -update
```

Le programme recherche les versions publiées sur GitHub, choisit le fichier x86_64 ou ARM64 et vérifie son empreinte SHA-256. Votre configuration est conservée. Pour une installation depuis une archive, le nouveau binaire doit démarrer et afficher la version attendue avant de remplacer l’ancien. Les paquets Debian sont mis à jour avec APT, qui peut demander votre mot de passe sudo. Une archive installée dans `/usr/local/bin` demande automatiquement votre mot de passe sudo si nécessaire ; une installation utilisateur accessible en écriture est mise à jour directement. Dans une session non interactive, utilisez `sudo qbpg update` pour une installation système. Python 3.9 ou plus récent, les certificats CA et une connexion Internet sont nécessaires. Sous CachyOS/Arch, installez ces dépendances avec `sudo pacman -S --needed python ca-certificates`.

Les versions alpha suivent les préversions publiées ; les versions stables suivent les versions stables. Si aucune version plus récente n’existe, la commande indique que qbpg OS est à jour. Enregistrez votre langue avec S dans les paramètres pour l’utiliser avec `--dashboard` ; l’accueil conserve English comme sélection initiale.

## Raccourcis clavier

| Touches | Action |
| --- | --- |
| Tab / Maj+Tab | Changer de vue |
| ↑ / ↓, Entrée | Sélectionner une ligne et ouvrir les détails |
| /, Échap | Filtrer les lignes et effacer le filtre |
| F1, F2, F3, F4 | Aide, Paramètres, Journaux, Panneaux |
| Q | Quitter |

## Thèmes et paramètres

Ouvrez les paramètres avec **F2**. Modifiez le thème ou le style des panneaux avec **← / →**. Les thèmes incluent Patrol, Purple, AMOLED, Midnight, Ocean, Ember, Graphite, Monochrome, High Contrast et Custom. Les panneaux peuvent être arrondis, carrés ou minimalistes.

Pour utiliser vos propres couleurs, sélectionnez le fond, l’accent ou le texte personnalisé, appuyez sur **Entrée**, saisissez une valeur comme `#31D6B0`, puis validez avec **Entrée**. La modification active le thème Custom. Appuyez sur **S** pour enregistrer. L’écran permet aussi de régler la largeur des panneaux, l’actualisation, la langue, la souris et les seuils.

## Options en ligne de commande

```sh
qbpg --config
qbpg --theme purple --lang fr
qbpg --json --refresh 1000
qbpg --doctor
```

Le fichier TOML se trouve dans `$XDG_CONFIG_HOME/qbpg-monitor/config.toml` ou, par défaut, dans `~/.config/qbpg-monitor/config.toml`.

## Journal systemd

Ouvrez Journaux avec **F3**. **L** alterne entre tous les niveaux, les avertissements et erreurs, et les erreurs seules. **/** recherche dans le texte, l’heure ou le nom de l’unité. **P** met en pause ou reprend l’actualisation. **E** exporte les entrées filtrées vers un fichier texte local. La vue nécessite l’accès au journal systemd. Les exports sont créés dans `$XDG_DATA_HOME/qbpg-monitor` ou `~/.local/share/qbpg-monitor`.

[Rapport de validation de l’alpha.1](docs/validation.fr.md) · [Feuille de route](ROADMAP.md) · [Sécurité](SECURITY.md) · [Contribuer](CONTRIBUTING.md)

