#!/usr/bin/env bash
set -euo pipefail

binary=$1
version=${2/-/\~}
destination=$3
architecture=$(dpkg --print-architecture)
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT

mkdir -p "$root/package/DEBIAN"
install -Dm755 "$binary" "$root/package/usr/bin/qbpg"
ln -s qbpg "$root/package/usr/bin/qbpg-monitor"
ln -s qbpg "$root/package/usr/bin/QBPG"
install -Dm644 LICENSE "$root/package/usr/share/doc/qbpg-monitor/copyright"
install -Dm644 README.md "$root/package/usr/share/doc/qbpg-monitor/README.md"
install -Dm644 README.fr.md "$root/package/usr/share/doc/qbpg-monitor/README.fr.md"

export LC_ALL=C
minimum_glibc=$(objdump -T "$binary" | sed -nE 's/.*\(GLIBC_([0-9.]+)\).*/\1/p' | sort -V | tail -n 1)
if [[ -z "$minimum_glibc" ]]; then
    echo "Could not identify the required glibc version" >&2
    exit 1
fi

cat > "$root/package/DEBIAN/control" <<EOF
Package: qbpg-monitor
Version: $version
Architecture: $architecture
Maintainer: qbpg <qbpg@users.noreply.github.com>
Depends: libc6 (>= $minimum_glibc), libgcc-s1, python3 (>= 3.9), ca-certificates
Section: admin
Priority: optional
Homepage: https://github.com/qbpg/qbpg-monitor
Description: qbpg OS terminal system monitor for Linux
 Shows live system metrics and explains sustained resource thresholds.
EOF

mkdir -p "$destination"
archive="$destination/qbpg-monitor_${2}_${architecture}.deb"
dpkg-deb --root-owner-group --build "$root/package" "$archive"
dpkg-deb --extract "$archive" "$root/verify"
"$root/verify/usr/bin/qbpg-monitor" --version

