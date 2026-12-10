# qbpg OS — 0.1.0-alpha.6

## English

System-wide archive installations now request sudo automatically when running `qbpg update`.

- Launch with `qbpg` (or `QBPG`). The welcome screen defaults to English; use Up/Down to select Français. Press Enter or wait five seconds to open the selected language.
- Display CPU, memory, network, storage and processes together. F4 opens panel selection, Space toggles a panel and S saves the layout.
- Run `qbpg update`, `qbpg --update` or `qbpg -update` to find and install a newer GitHub release for your architecture. Downloads are verified against SHA256SUMS; archive replacements are checked before the installed binary is replaced. Debian installations update through APT.
- Archives include `install.sh`, which installs the launch commands in `/usr/local/bin` for use across terminal shells. Python 3 and CA certificates are required for updates.
- Existing `qbpg-monitor` commands and configuration files remain compatible. This is a Linux terminal application, not a bootable operating system.

## Français

Les installations système depuis une archive demandent maintenant sudo automatiquement avec `qbpg update`.

- Lancez `qbpg` (ou `QBPG`). L’accueil sélectionne English par défaut ; utilisez Haut/Bas pour choisir Français. Entrée ou un délai de cinq secondes ouvre la langue sélectionnée.
- Affichez ensemble le processeur, la mémoire, le réseau, le stockage et les processus. F4 ouvre la sélection, Espace active un panneau et S enregistre la disposition.
- Lancez `qbpg update`, `qbpg --update` ou `qbpg -update` pour installer une version GitHub plus récente adaptée à votre architecture. Les téléchargements sont vérifiés avec SHA256SUMS ; le binaire d’une archive est contrôlé avant remplacement. Les installations Debian passent par APT.
- Les archives incluent `install.sh`, qui installe les commandes dans `/usr/local/bin` pour les différents shells. Python 3 et les certificats CA sont nécessaires aux mises à jour.
- La commande `qbpg-monitor` et les fichiers de configuration restent compatibles. Il s’agit d’une application de terminal Linux, pas d’un système d’exploitation amorçable.

GNU/Linux x86_64 and ARM64 archives and Debian packages are attached below. Builds use Ubuntu 24.04 and require compatible glibc. Verify the file you download with SHA256SUMS.
