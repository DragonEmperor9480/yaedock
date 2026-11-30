<p align="center">
  <img src="website/src/assets/icon.svg" width="120" alt="YaeDock logo">
</p>

<h1 align="center">YaeDock</h1>

<p align="center">
  Turn an Android phone into a live stats panel and control dock for your Linux PC.
</p>

<p align="center">
  <a href="https://github.com/DragonEmperor9480/yaedock/releases/latest"><img src="https://img.shields.io/github/v/release/DragonEmperor9480/yaedock?include_prereleases&label=version" alt="Latest version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/DragonEmperor9480/yaedock" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/PC-Linux%20with%20systemd-informational" alt="PC: Linux with systemd">
  <img src="https://img.shields.io/badge/phone-Android%208.0%2B-informational" alt="Phone: Android 8.0+">
</p>

<p align="center">
  <a href="https://yaedock.amrutlabs.in">Website</a> ·
  <a href="https://yaedock.amrutlabs.in/docs">Docs</a> ·
  <a href="https://github.com/DragonEmperor9480/yaedock/releases/latest">Download</a>
</p>

## Contents

- [Features](#features)
- [Requirements](#requirements)
- [Quick start](#quick-start)
  - [1. Install on the PC](#1-install-on-the-pc)
  - [2. Add packages for the extras](#2-add-packages-for-the-extras)
  - [3. Get the app](#3-get-the-app)
  - [4. Pair](#4-pair)
  - [Commands](#commands)
  - [Update](#update)
  - [Uninstall](#uninstall)
- [Build](#build)
- [License](#license)
- [Name inspiration](#name-inspiration)

## Features

### 📊 Your PC at a glance

| Feature | What it does |
|---|---|
| **Live stats** | CPU, every GPU, memory, temperatures, network, disk and battery, refreshed every second, for about 0.3% of one CPU core. |
| **Game frame rates** | FPS with 1% and 0.1% lows from MangoHud, on the phone instead of over your game. |
| **Play history** | What you played, when, for how long and how smoothly, by day, week and month. Drag along a session's graph to see what the temperatures were when the frame rate dipped. |
| **Media** | What's playing on the PC, with its cover, a seek bar and controls in the app and the notification shade. |

### 🎛️ Control it from your hand

| Feature | What it does |
|---|---|
| **Controls** | Volume per app, the mic, brightness, power profiles, lock, sleep and power off. |
| **Capture** | Silent screenshots with Spectacle, and OBS recordings started from the phone. |
| **Shortcuts** | Your own buttons that run your own commands on the PC. |

### 📱 Phone as…

| Feature | What it does |
|---|---|
| **Extra screen** | Extend your desktop onto the phone and drag windows onto it, or mirror a monitor. |
| **Microphone** | The phone's mic, for any program on the PC. |
| **Speaker** *(beta)* | The PC's sound, played on the phone. |
| **Webcam** *(beta)* | The back or front camera, for calls and OBS. |
| **Keyboard & mouse** *(beta)* | A trackpad and keyboard for a PC across the room. |
| **Game controller** *(beta)* | Turn the phone sideways into a pad games see as an Xbox-style controller. |

### 🌙 Made for a stand

| Feature | What it does |
|---|---|
| **Dock mode** | A landscape layout that keeps the screen on while charging. |
| **Night mode** | Pure black, easy on OLED. |
| **Make it yours** | Five themes with matching app icons, 11 clock faces, or your own clock as an SVG (start from [`clocks/example.svg`](clocks/example.svg)). |

### 🔒 Simple and private

| Feature | What it does |
|---|---|
| **Wi-Fi or USB cable** | Plug in for less delay, unplug and it's back on Wi-Fi. Pair by QR code, or by cable with no network at all. |
| **Local only** | Encrypted, paired phones only, with no accounts and no cloud. |
| **One program on the PC** | `yaedock` is the menu, the daemon and every command. `yaedock check` says what's missing and how to add it. |
| **Updates** | `yaedock update` on the PC; the app updates itself, and the PC too. |

## Requirements

- A Linux PC with systemd
- An Android 8.0+ phone on the same network

## Quick start

### 1. Install on the PC

As yourself, not with sudo:

```sh
curl -fsSL https://github.com/DragonEmperor9480/yaedock/releases/latest/download/install.sh | sh
```

It downloads YaeDock for your processor (x86_64 or 64-bit ARM), checks it against the release's `SHA256SUMS`, installs it in `~/.local/bin`, and opens the setup guide.

<details>
<summary>Install by hand instead</summary>

Download `yaedock` (or `yaedock-aarch64` on ARM) from the [latest release](https://github.com/DragonEmperor9480/yaedock/releases/latest), then:

```sh
chmod +x yaedock
./yaedock --install
```

A program you built yourself installs the same way.
</details>

### 2. Add packages for the extras

Stats, brightness, volume and media controls work with nothing extra. These packages turn on the rest:

| For | Packages |
|---|---|
| The PC's screen on the phone, and the phone as a camera | GStreamer with its tools, base, good and bad plugins, its PipeWire plugin, and H.264 (VA-API for Intel and AMD graphics, libav, x264 or OpenH264) |
| The phone as a microphone or speaker | PipeWire's PulseAudio server and `pactl` |
| The phone's microphone, compressed | libopus |
| Switching power profiles | power-profiles-daemon, or tuned-ppd on Fedora |
| Silent screenshots | Spectacle |
| Recording the screen | OBS Studio |
| GPU names | hwdata |

Everything at once, on:

**Arch, CachyOS, Manjaro, EndeavourOS**
```sh
sudo pacman -S --needed gstreamer gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugin-pipewire gst-plugin-va gst-libav gst-plugins-ugly pipewire-pulse libpulse opus power-profiles-daemon spectacle obs-studio hwdata
```

**Debian, Ubuntu, Linux Mint, Pop!_OS**
```sh
sudo apt-get install gstreamer1.0-tools gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-pipewire gstreamer1.0-libav gstreamer1.0-plugins-ugly pipewire-pulse pulseaudio-utils libopus0 power-profiles-daemon kde-spectacle obs-studio hwdata
```

**Fedora**
```sh
sudo dnf install gstreamer1 gstreamer1-plugins-base gstreamer1-plugins-good gstreamer1-plugins-bad-free pipewire-gstreamer gstreamer1-plugin-openh264 pipewire-pulseaudio pulseaudio-utils opus tuned-ppd spectacle obs-studio hwdata
```

**openSUSE**
```sh
sudo zypper install gstreamer-utils gstreamer-plugins-base gstreamer-plugins-good gstreamer-plugins-bad gstreamer-plugin-pipewire gstreamer-plugin-openh264 pipewire-pulseaudio pulseaudio-utils libopus0 power-profiles-daemon spectacle obs-studio hwdata
```

Spectacle and OBS Studio are large; leave them out if you won't take screenshots or record from the phone. Most desktops already have most of these.

You don't need to work this out yourself: `yaedock check` says what your PC lacks and gives the command that installs just that, for your package manager. In the menu, pick the problem with ↑↓ and press `a` to run it.

### 3. Get the app

| Phone | Download |
|---|---|
| Almost every phone | [**yaedock-app-arm64.apk**](https://github.com/DragonEmperor9480/yaedock/releases/latest/download/yaedock-app-arm64.apk) |
| Older 32-bit phones | [yaedock-app-arm32.apk](https://github.com/DragonEmperor9480/yaedock/releases/latest/download/yaedock-app-arm32.apk) |
| Emulators and Chromebooks | [yaedock-app-x86_64.apk](https://github.com/DragonEmperor9480/yaedock/releases/latest/download/yaedock-app-x86_64.apk) |

### 4. Pair

The setup guide checks your PC, starts YaeDock in the background and shows a QR code. Open the app and scan it. Done.

Or plug the phone into the PC by USB cable while the code shows, and it pairs over the cable, even with no network at all. The cable needs YaeDock's USB rule; `yaedock check` gives the command.

### Commands

Run `yaedock` on its own for a menu that does all of this.

| Command | What it does |
|---|---|
| `yaedock` | The menu: status, pairing, features and updates |
| `yaedock setup` | The setup guide again |
| `yaedock check` | What works on this PC, and the command that fixes the rest |
| `yaedock status` | Whether YaeDock is running, and which phones are connected |
| `yaedock pair` | Pair another phone |
| `yaedock devices` | List paired phones |
| `yaedock unpair` | Forget a paired phone |
| `yaedock fps on` | Game frame rates and play history through MangoHud; `off` stops them |
| `yaedock fps hide` | Hide MangoHud's overlay on the PC and keep the numbers on the phone; `show` brings it back |
| `yaedock fps reset` | Start the MangoHud config afresh, keeping the old one as a backup |
| `yaedock play` | What you played today and this week; `play clear` deletes the history |
| `yaedock obs on` | Screen recording through OBS Studio; `off` stops it |
| `yaedock shortcuts add "Steam" "steam"` | A button on the phone that runs a command on the PC |
| `yaedock brightness 70` | Set the screen brightness in percent |
| `yaedock volume 50` | Set the volume; or `--mute`, `--unmute` |
| `yaedock service start` | Start YaeDock in the background; also `stop`, `restart`, `enable`, `disable` |

`yaedock help <command>` explains any of them.

### Update

```sh
yaedock update
```

Or open About in the app and tap Check now: it updates the app, and can update the PC too. The app only checks GitHub when you ask, unless you turn on its daily check.

### Uninstall

```sh
yaedock fps off      # take YaeDock's lines out of your MangoHud config
yaedock obs off      # and out of OBS Studio, if you turned recording on
yaedock uninstall    # remove the program and the background service
```

`yaedock uninstall` asks whether to delete your paired phones and certificate too; keep them, and installing again reconnects your phones without pairing. `--purge` deletes them without asking. To delete the play history as well, run `yaedock play clear` before uninstalling: it's kept in `~/.local/share/yaedock/`.

If `yaedock check` added rules for the USB cable or keyboard & mouse, remove them with:

```sh
sudo rm -f /etc/udev/rules.d/70-yaedock-usb.rules /etc/udev/rules.d/70-yaedock-uinput.rules /etc/modules-load.d/yaedock-uinput.conf
```

Then uninstall the app on the phone.

## Build

```sh
# PC
cd daemon && cargo build --release

# Phone (JDK 17+, Android SDK)
cd android && ./gradlew assembleDebug
```

## License

[GPL-3.0-or-later](LICENSE) · Made by [DragonEmperor9480](https://github.com/DragonEmperor9480)

## Name inspiration

**Yae** comes from Yae Miko, from *Genshin Impact*: the pink-haired kitsune who is the Guuji of the Grand Narukami Shrine in Inazuma, wields Electro, and keeps a sharp eye on everything around her. A clever fox watching over things suits an app that keeps an eye on your PC.

**Dock** is what the phone becomes: set it on a stand beside your PC and it's a dock that shows how the PC is doing and puts its controls in reach.

The logo brings the two together:

- **The fox** is a nod to Yae Miko, in her pink.
- **The ring around it** is one of the app's gauges, like the ones on the Stats screen.
- **The teal dot** below is the app's accent colour, like a status light on a dock.

YaeDock is a fan-made name and isn't affiliated with or endorsed by HoYoverse.
