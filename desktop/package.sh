#!/bin/sh
# Makes the Windows program, the Linux program and the Ubuntu package in desktop/out. DOTNET can name another dotnet.
set -e; cd "$(dirname "$0")"; dotnet=${DOTNET:-dotnet}; v=$(sed -n 's:.*<Version>\(.*\)</Version>.*:\1:p' CatCursor.csproj); rm -rf out
for r in win-x64 linux-x64; do $dotnet publish -c Release -r $r -o out/$r -nologo -v q; done
d=out/deb; mkdir -p $d/DEBIAN $d/usr/bin $d/usr/lib/cat-cursor $d/usr/share/applications $d/usr/share/icons/hicolor/256x256/apps $d/usr/share/doc/cat-cursor
install -m 755 out/linux-x64/cat-cursor $d/usr/lib/cat-cursor/; ln -s ../lib/cat-cursor/cat-cursor $d/usr/bin/cat-cursor; cp ../Fonts/OFL.txt $d/usr/share/doc/cat-cursor/Figtree-OFL.txt
# The last picture in the .ico is the largest, and it is a PNG
python3 - $d/usr/share/icons/hicolor/256x256/apps/cat-cursor.png <<'P'
import struct, sys
b = open('cat.ico', 'rb').read(); n = struct.unpack_from('<H', b, 4)[0]; size, at = struct.unpack_from('<II', b, 6 + 16 * (n - 1) + 8); open(sys.argv[1], 'wb').write(b[at:at + size])
P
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
Depends: libc6 (>= 2.27), libstdc++6, libx11-6, libxext6, libxfixes3, libxi6, libxss1, libxrandr2, libxcursor1, libice6, libsm6, libfontconfig1, libegl1, libgl1, libgl1-mesa-dri
Recommends: pulseaudio-utils
Description: A little cat that runs after your mouse
 Replaces the pointer with an animated cat that follows it and reacts to
 clicks, scrolling and typing. Needs an X11 session.
D
chmod -R go-w $d; dpkg-deb --root-owner-group --build $d out/cat-cursor_${v}_amd64.deb; rm -rf $d; ls -l out/*/cat-cursor* out/*.deb
