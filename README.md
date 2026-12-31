<img src="docs/logo.png" width="96" alt="">

# Riwaq

**A quieter place for your digital life.**

[Download](#download) · [What you need](#what-you-need) · [Install](#install) · [First steps](#first-steps) · [Features](#what-it-does) · [Questions](#questions) · [Privacy](PRIVACY.md) · [Licence](#licence)

A *riwaq* is the arcade around the courtyard of a mosque: a shaded, open place between the noise of the street and the prayer hall. This app tries to be that place on your screen.

You look at your desktop and your phone many times a day. Riwaq gives that moment some calm, with peaceful Islamic wallpapers, an ayah or hadith that names its source, and small widgets such as the Hijri date and the next prayer. Tell it how you feel, and it finds a picture and words to match. Let it follow the day, and it moves from the light of Fajr to a quiet night.

It should be peaceful even while you use it. It sends no notifications, pushes no recommendations, shows no advertisements and never asks you to make an account. It is free, open source and works without internet, on Windows, macOS, Linux and Android. Only the weather widget goes online, and it is off until you add it.

https://github.com/user-attachments/assets/1a4932d8-5cf0-450b-a4cf-f41f321a3433

![The Discover page with a painted green courtyard and the categories](docs/discover.jpg)

[Watch the launch video](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-launch-video.mp4) or its [phone version](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-launch-video-phone.mp4), animated from the app's own design.

## Download

| System | File | Notes |
| --- | --- | --- |
| Windows 10 and 11 | [Riwaq-Windows-setup.exe](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Windows-setup.exe) | 64-bit |
| macOS | [Riwaq-Mac.dmg](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Mac.dmg) | Apple and Intel Macs |
| Android 8 and newer | [Riwaq-Android.apk](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Android.apk) | Phones and tablets |
| Debian and Ubuntu | [Riwaq-Linux.deb](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Linux.deb) | 64-bit |
| Other Linux | [Riwaq-Linux.AppImage](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Linux.AppImage) | 64-bit |

## What you need

| | Windows | macOS | Android | Linux |
| --- | --- | --- | --- | --- |
| **System** | Windows 10 or 11, 64-bit | macOS 11 Big Sur or newer | Android 8 or newer | Ubuntu 22.04, Debian 12 or newer, or a similar system |
| **Processor** | Intel or AMD | Apple or Intel | Any | Intel or AMD, 64-bit |
| **Download** | About 100 MB | About 110 MB | About 50 MB | About 105 MB (.deb) or 180 MB (.AppImage) |
| **Internet** | Not needed | Not needed | Not needed | Not needed |

Internet is used for one thing only, the optional weather widget. On Windows, the installer adds Microsoft's WebView2 if your computer does not have it yet, and that step needs a connection. You do not need an account, a subscription or a strong graphics card.

## Install

Riwaq is free and is not signed with a paid Microsoft or Apple certificate yet, so your system asks once before it opens. Only do this with a file you downloaded from this page. [The release page](https://github.com/mirza-n-islam/riwaq/releases/latest) shows the SHA-256 of every file if you want to check it.

**Windows**

1. Open `Riwaq-Windows-setup.exe`.
2. If a blue box appears, choose **More info**, then **Run anyway**.
3. Follow the installer, then open Riwaq from the Start menu.

**macOS**

1. Open `Riwaq-Mac.dmg` and drag Riwaq to **Applications**.
2. Open Riwaq once. macOS blocks it the first time.
3. Go to **System Settings, Privacy & Security**, scroll down and choose **Open Anyway**.

**Android**

1. Open `Riwaq-Android.apk` on your phone.
2. Allow your browser or file manager to install apps when it asks.
3. Open Riwaq. In **Settings, Widgets**, you can put the widget on your home screen.

**Linux**

- Debian and Ubuntu: `sudo apt install ./Riwaq-Linux.deb`
- Other systems: `chmod +x Riwaq-Linux.AppImage`, then open it.

**Update:** install the new version over the old one. Your favorites and settings stay.

**Remove:** uninstall Riwaq the usual way for your system. On macOS and Linux, turn off **Start with the computer** in Settings first.

## First steps

1. **Answer the six questions,** or skip them. Then open Discover or Wallpapers, select a picture and choose **Apply Wallpaper**.
2. **Say how you feel.** Moodboard finds pictures for your mood and color, with an ayah or hadith if you want one.
3. **Add widgets.** In Widget Studio choose **Add a widget**, then drag it where you like. On a phone the switches are in **Settings, Widgets**.
4. **Set your city, time zone and time format.** They are in Settings, and prayer times and weather use it. Riwaq never asks for your location.
5. **Choose a translation.** English or Bangla, in Reflections on a computer and in Settings on a phone.
6. **Let it change by itself,** if you like: take turns through a group, or follow the day from Fajr to night.

## What it does

- **200 calm wallpapers, each one also in an upright version.** Mosques, courtyards, lamps, desert, mountains, sea, forest, moon, geometry and calligraphy, each in one clear category. There are photographs, original artwork, painted scenes and two museum paintings. All of them are CC0, and the size the app shows is the size of the file.
- **Painted Light.** 115 painted scenes, each composed once for a computer in 4K and once for a phone. There are no people and no words on them, so an ayah, a clock or a note of your own can go on top.
- **Moodboard.** Pick a feeling, a second one if you like, a color and an atmosphere. You get wallpapers that suit them with an ayah or hadith, or pictures only. The words can change every day, every hour or stay.
- **Widget Studio.** Ayah or hadith, clock, Hijri date, the next prayer or all five, sehri and iftar, weather, days to Ramadan, dhikr counter and a line of your own. Each widget can be more or less see-through. On a computer you place them yourself, start from a preset and save your own layouts.
- **A start made for you.** When you open Riwaq for the first time it asks six short questions: language, city with a 12 or 24 hour clock, the wallpapers you like, your mood, the look, and what your screen should show. Skip any of them, and change every answer later in Settings.
- **Every screen on its own.** Choose a wallpaper for display 1, display 2 or both, and an upright one for an upright monitor. On Windows and Android the lock screen can have a picture of its own. macOS always shows the desktop's wallpaper there.
- **See it first, undo it after.** Look at a wallpaper full screen with your widgets on it, and put the old one back with one click.
- **Dhikr counter.** Click it on your Windows or Mac desktop, or tap it on your phone's home screen, and it counts. Choose from 15 dhikr, each with its Arabic, its meaning and its source, and let several follow one another.
- **Sehri, iftar and Ramadan mode.** The times of the fast for your city. Ramadan mode counts the days before the month and brings the fasting times by itself when it begins.
- **Appearance Studio.** Twenty themes, your own colors, card styles, corners and seven app icons. A theme changes Riwaq and never your wallpaper. Choose the Arabic, Bangla and English letters here too, or turn on large text and strong contrast.
- **Reflection Library.** Every text in the app by topic, with search, its source and, for hadith, its grade.
- **Wallpapers that follow you.** Take turns through a group, follow the light from Fajr to night, or choose pictures for Ramadan, Eid and other days of the Islamic calendar.
- **Download and preview.** See a wallpaper full screen before you use it, and save it with or without an ayah or hadith on it.
- **Bangla and English.** Choose the language of the translations. Both are by Rowwad Translation Center for ayat and from HadeethEnc.com for hadith.
- **Your own photos.** Move, darken or soften a photo and put your widgets on it. It stays on your device. The words of an ayah or hadith can never be edited.
- **From the tray or menu bar.** On Windows and macOS: next wallpaper, pause, widgets on or off.
- **Light.** On a computer the window closes completely, and only a small service that uses under 20 MB (measured on Linux) stays asleep behind it. On Android nothing stays running.

No account and no tracking. Riwaq goes online for one thing only: when you turn on the weather widget, it asks [Open-Meteo.com](https://open-meteo.com) about once an hour. It sends the rough place of the city you chose, nothing about you. More in [PRIVACY.md](PRIVACY.md).

| Moodboard in Bangla | Widgets |
| --- | --- |
| ![Moodboard with Bangla translations](docs/mood.jpg) | ![Clock, Hijri date, sehri and iftar, dhikr counter and an ayah on a wallpaper](docs/widgets.jpg) |
| **Library** | **Themes** |
| ![The wallpaper library with its filters](docs/wallpapers.jpg) | ![Appearance Studio with its themes](docs/appearance.jpg) |
| **The questions at the start** | **A wallpaper for each display** |
| ![Choosing the kinds of wallpaper you like](docs/setup.jpg) | ![The menu of a wallpaper with Display 1, Display 2 and both](docs/displays.jpg) |

![Riwaq on Android: Discover, the widgets with sehri and iftar, and the questions at the start](docs/phone.jpg)

## Questions

**Is it really free?** Yes. There are no ads, no paid parts and no account, and the code is open.

**Will it slow my computer down?** It should not. A still wallpaper uses nothing after it is shown, and the window closes completely. Only a small service sleeps in the background.

**How do I count dhikr?** Add **Dhikr counter** in Widget Studio, then click it on your desktop. On a phone, turn it on in **Settings, Widgets** and tap the home screen widget. On Linux, count in Widget Studio. Each dhikr is counted as often as its hadith says, such as 33, 33 and 34 [after the prayer](https://hadeethenc.com/en/browse/hadith/6259) or 100 a day for [SubhanAllahi wa bihamdihi](https://hadeethenc.com/en/browse/hadith/5516). Where the source gives no number, Riwaq counts to 33 and says so in the list.

**Can the lock screen have its own wallpaper?** On Windows and Android, yes. On macOS the lock screen always shows the desktop's wallpaper, and Linux has no common way to set it.

**Why does my desktop show another picture?** A program such as Wallpaper Engine draws over it. Riwaq tells you when it sees that one running.

**Can I use my own pictures?** Yes. Choose **Add wallpaper**. They stay on your device.

**Why does a prayer time differ from my mosque?** Riwaq calculates the times (University of Karachi method, Hanafi Asr), so they can differ by a few minutes. Follow your local announcement to start and end a fast.

**Why is the Hijri date a day off?** Riwaq uses the calculated Umm al-Qura calendar. You can move the date by up to two days, in Reflections on a computer and in Settings on a phone.

**The weather does not appear.** It needs a connection, and Riwaq hides weather that is more than three hours old. It tries again by itself.

**I found a mistake in an ayah, hadith or translation.** Please [tell us](https://github.com/mirza-n-islam/riwaq/issues/new/choose) and name your source. These reports come first.

More help is in [SUPPORT.md](SUPPORT.md).

## Status

Version 1.3.0, for Windows, macOS, Linux and Android. [CHANGELOG.md](CHANGELOG.md) lists what changed. The apps are tested automatically and need trying on more devices, so please [open an issue](https://github.com/mirza-n-islam/riwaq/issues/new/choose) if something looks wrong on yours. Next is a review of the texts by a scholar, and later live wallpapers.

## How it is built

| Part | What it does |
| --- | --- |
| `crates/service` | Sets the wallpaper and draws the widgets on it, then sleeps. The only part that stays running. |
| `crates/desktop` | The window, made with Tauri 2. It edits the settings and quits when you close it. |
| `crates/core` | Settings, sourced texts, Hijri dates and prayer times for the desktop. |
| `android` | The Android app, in Kotlin with no added libraries: wallpaper, home screen widget and wallpapers that change. |
| `content` | Texts, fonts and wallpapers. `wallpapers` is for computers, `phone` is for phones. |
| `themes` | Themes made by the community. |
| `design` | The interface as it was designed. `tools/ui.py` turns it into the pages both apps show: one small file of plain JavaScript for each part, and one shared style sheet. |

## Build it

**Desktop.** You need Rust 1.89 or newer. On Linux also install `libwebkit2gtk-4.1-dev`, `librsvg2-dev` and `libxdo-dev`.

```sh
cargo build --release -p riwaq-service
cargo build --release -p riwaq-desktop
RIWAQ_LIBRARY=content/wallpapers target/release/riwaq
```

**Android.** You need JDK 21 and the Android SDK.

```sh
cd android
gradle assembleDebug
```

Run the tests with `cargo test` and `gradle testDebugUnitTest`.

## Religious texts

Every text has a source. Every translation has a translator. Every narration has a reference.

The words are copied by `tools/texts.py` from the pinned files in `content/sources`, never typed or generated, and each build checks that every character still matches.

| Text | Source |
| --- | --- |
| Qur’an, Arabic | [Tanzil Project](https://tanzil.net), Uthmani text 1.1, verbatim, CC BY 3.0 |
| Translation of the meanings of the Qur’an, English | Rowwad Translation Center, version 1.0.22, from [QuranEnc.com](https://quranenc.com) |
| Translation of the meanings of the Qur’an, Bangla | Rowwad Translation Center, version 1.1.4, from [QuranEnc.com](https://quranenc.com) |
| Hadith, Arabic, English and Bangla | [HadeethEnc.com](https://hadeethenc.com), which grades each hadith. The app shows the grade, sahih or hasan |

Which text is shown for which feeling is an editorial suggestion by the makers of the app. It is not religious guidance, and no scholar has reviewed it yet. If you can review it, or you find a mistake, please open an issue and name the source. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributors

1. [Nayeem Mirza](https://github.com/mirza-n-islam): idea, direction, design decisions and testing
2. [Claude](https://claude.ai) by Anthropic: code and artwork, under that direction

Want to help? Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). For a security problem, see [SECURITY.md](SECURITY.md).

## Licence

An open-source project by Nayeem Mirza.

Copyright © 2026 Nayeem Mirza.

Licensed under the MIT License.

Official website: [nayeemmirza.com](https://nayeemmirza.com)

Code: [MIT](LICENSE). The Riwaq name and logo are not part of that licence. Wallpaper artwork and photographs: CC0 1.0. Fonts: SIL Open Font License 1.1. Religious texts are **not** covered by the MIT licence: they keep the terms of their own sources, [Tanzil](https://tanzil.net), [QuranEnc.com](https://quranenc.com) and [HadeethEnc.com](https://hadeethenc.com). Details are in [CREDITS.md](CREDITS.md).
