# Cat Cursor

Your mouse pointer, replaced by a little cat that runs after your mouse. Or a fox. Or a bunny.

> This is a fork of [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor). It adds the playground, sprite sheet and mechanism screens and nine more cats, and runs the same on Windows and Ubuntu. The download links below are for the original, without those. Build this one with `./build.sh` on a Mac, or `desktop/package.sh` for Windows and Ubuntu.

![Characters running and talking](docs/demo.gif)

**[Download for Mac](https://github.com/brocketdesign/cat-cursor/releases/latest/download/Cat-Cursor.zip)** · macOS 14 or later, Apple Silicon and Intel

**[Download for Windows](https://github.com/brocketdesign/cat-cursor/releases/latest/download/Cat-Cursor-Windows.zip)** · Windows 10 or 11, new and a little less tested

[Watch the video](https://github.com/brocketdesign/cat-cursor/releases/latest/download/cat-cursor-square.mp4)

## Install on a Mac

1. Download and open the zip, then drag **Cat Cursor** to your Applications folder.
2. Open it. macOS blocks it the first time, because the app isn't registered with Apple (that needs a paid developer account).
3. Go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**. You only do this once.

## Install on Windows

Open **cat-cursor.exe**. Windows 10 and 11 show a blue warning, because the app isn't signed (that needs a paid certificate): click **More info > Run anyway**. There is nothing else to install. To remove the app, quit it from its icon next to the clock and delete the file.

## Install on Ubuntu

`sudo apt install ./cat-cursor_1.5.0_amd64.deb`, then open **Cat Cursor** from your programs. `sudo apt remove cat-cursor` takes it away again. Tested on 20.04, 22.04 and 24.04.

It needs an **X11 session**. Under Wayland, programs may not see the pointer outside their own windows, so the cat mostly stands still there and the window says so. Where the sign-in screen offers **Ubuntu on Xorg** (the gear), choose that.

## Turning it off

The app asks for no permissions and never goes online. To turn the cat off, press Control-Option-Command-C on a Mac or Control-Alt-Shift-C elsewhere, or use its icon in the menu bar or next to the clock. Quitting brings your normal arrow back.

## What it does

![Every reaction](docs/reactions.png)

Clicks, scrolling, purring and dizzy falls have soft sound effects, and each animal has its own voice. Turn them on or off in the app's icon menu, or set the volume in the **Cursor** tab.

It also has a ball of yarn you can throw around the screen (in the same menu).

## The window (this fork)

![Sprite sheet and mechanism](docs/screens.png)

- **Playground**: click a reaction to see the cat do it, drag the yarn out onto your desktop, right-click the pretend file, or switch to the next cat.
- **Sprite sheet**: every move as pictures. Click one to see it frame by frame.
- **Mechanism**: turn the cat in eight directions, step through frames, slow it down, and show its bones.
- **Customize**: everything about how it looks and behaves.

Left alone, the cat now sits, lies down and then sleeps.

## 12 characters

![The built-in characters](docs/characters.png)

This fork adds Snow, Russian Blue, Persian, Bengal, Scottish Fold, Moo, Mackerel, Sphynx and Tortie.

## 6 superheroes

![Voltpaw, Emberfox, Frostbun, Bouldor, Duskclaw and Novahound](docs/heroes.png)

Move fast or click to see their powers: lightning, fire, ice, earthquakes, shadow smoke and stars. They're at the end of the **Styles** row. You can also give a cape, a hero suit or a power to your own characters.

[Watch them in action](https://www.youtube.com/shorts/15-0VEQwVsY)

## A little person

The Windows and Linux version also has **페비쵸비**, a chibi with a hat and long hair, and **Chibi** is a choice under Character, so you can make others with your own colours, hat size and hair length. It is unofficial fan work of a character from Wuthering Waves by Kuro Games, modelled here from scratch and not for sale.

It uses the same joints and moves as the animals. What it adds: a colour for every bone, a flat bone for the brim, an ink line between pieces, and a face with hair (`Chibi.cs`, and `person()` in `cat.hlsl`).

## Make your own

Change the colours, pattern, eyes, ears, tail and accessories, use any emoji or your own picture, or press **Surprise me**. The app's icons change to match.

![The customize window](docs/make-your-own.png)

## Build it yourself

`./build.sh` builds the app, zips it and installs it in `~/Applications`. It needs Xcode's command line tools and nothing else.

| File | What's in it |
|---|---|
| `Pose.swift` | The moves |
| `Clip.swift` | The moves cut into frames |
| `Rig.swift` | The bones |
| `Renderer.swift` | The GPU drawing |
| `Follower.swift` | Reactions to the mouse |
| `Style.swift` | The built-in characters |
| `Screens.swift` | Playground, sprite sheet and mechanism |
| `Powers.swift` | The superheroes' powers |

Windows and Linux share one program in `desktop/` (C#, .NET 10 and Avalonia). `desktop/package.sh` makes the Windows .exe, the Linux program and the Ubuntu package on any Linux machine with the .NET 10 SDK, and GitHub builds and tests every change on Windows. Its files have the same names as the Mac's; `Windows.cs` and `Linux.cs` hold what differs. `cat-cursor --bench` shows how long a picture takes on your graphics card.

On a Mac, your own styles are saved in `~/Library/Application Support/Cat Cursor/styles.json`. `CATCURSOR_DIR=$(mktemp -d) "build/Cat Cursor.app/Contents/MacOS/CatCursor" --logictest` runs the checks without moving your pointer, and `--uitest <folder>` instead of `--logictest` clicks through the window and saves pictures of it. The desktop version takes the same options, plus `--screentest <folder>`; the last two move the real pointer, so run them under `xvfb-run -a`. `promo/` draws the video and pictures, and `promo/sound.py` makes every sound and the music.

Inspired by the "Cat cursor" concept by [bitan paul (@bitan_builds)](https://x.com/bitan_builds/status/2136065279038029899). All code and drawings here were made from scratch. The window's font is [Figtree](https://github.com/erikdkennedy/figtree) (SIL Open Font License, see `Fonts/OFL.txt`).
