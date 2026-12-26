#!/bin/sh
# Builds the Linux program and the Ubuntu package target/linux/cat-cursor_*.deb. Build it on the oldest system it should run on.
set -e; cd "$(dirname "$0")"; v=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); cargo build --release --locked; o=target/linux; d=$o/deb; rm -rf $o
mkdir -p $d/DEBIAN $d/usr/bin $d/usr/share/applications $d/usr/share/icons/hicolor/256x256/apps $d/usr/share/doc/cat-cursor
install -m 755 target/release/cat-cursor $d/usr/bin/; cp assets/OFL.txt $d/usr/share/doc/cat-cursor/Figtree-OFL.txt; CATCURSOR_DIR=$(mktemp -d) target/release/cat-cursor --icon $d/usr/share/icons/hicolor/256x256/apps/cat-cursor.png --size 256
cat > $d/usr/share/applications/cat-cursor.desktop <<D
[Desktop Entry]
Type=Application
Name=Cat Cursor
Comment=A little cat that runs after your mouse
Exec=cat-cursor
Icon=cat-cursor
StartupWMClass=cat-cursor
Categories=Utility;Amusement;
D
cat > $d/DEBIAN/control <<D
Package: cat-cursor
Version: $v
Architecture: amd64
Maintainer: Cat Cursor <noreply@example.com>
Section: x11
Priority: optional
Installed-Size: $(du -sk $d/usr | cut -f1)
Depends: libc6 (>= 2.30), libgcc-s1, libx11-6, libx11-xcb1, libxcursor1, libxfixes3, libxi6, libxss1, libxkbcommon0, libxkbcommon-x11-0, libegl1, libegl-mesa0, libgl1-mesa-dri, fontconfig
Recommends: pulseaudio-utils, zenity
Description: A little cat that runs after your mouse
 Replaces the pointer with an animated cat that follows it and reacts to
 clicks, scrolling and typing. Needs an X11 session.
D
chmod -R go-w $d; dpkg-deb --root-owner-group --build $d $o/cat-cursor_${v}_amd64.deb; rm -r $d; ls -l $o
