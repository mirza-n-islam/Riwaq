<img src="docs/logo.png" width="96" alt="">

# Riwaq

**A quieter place for your digital life.**

A *riwaq* is the arcade around the courtyard of a mosque: a shaded, open place between the noise of the street and the prayer hall. This app tries to be that place on your screen.

You look at your desktop and your phone many times a day. Riwaq gives that moment some calm, with peaceful Islamic wallpapers, an ayah or hadith that names its source, and small widgets such as the Hijri date and the next prayer. Tell it how you feel, and it finds a picture and words to match. Let it follow the day, and it moves from the light of Fajr to a quiet night.

It should be peaceful even while you use it. It sends no notifications, pushes no recommendations, shows no advertisements and never asks you to make an account. It is free, open source and works without internet, on Windows, macOS, Linux and Android. Only the weather widget goes online, and it is off until you add it.

https://github.com/user-attachments/assets/28f402c7-ded4-4167-9e98-27089e3585b3

![The Discover page with a starry sky and the categories](docs/discover.jpg)

[Watch the launch video](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-launch-video.mp4) or its [phone version](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-launch-video-phone.mp4), animated from the app's own design.

## Download

| System | File | Notes |
| --- | --- | --- |
| Windows 10 and 11 | [Riwaq-Windows-setup.exe](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Windows-setup.exe) | 64-bit |
| macOS | [Riwaq-Mac.dmg](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Mac.dmg) | Apple and Intel Macs |
| Android 8 and newer | [Riwaq-Android.apk](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Android.apk) | Phones and tablets |
| Debian and Ubuntu | [Riwaq-Linux.deb](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Linux.deb) | 64-bit |
| Other Linux | [Riwaq-Linux.AppImage](https://github.com/mirza-n-islam/riwaq/releases/latest/download/Riwaq-Linux.AppImage) | 64-bit |

Riwaq is free and is not signed with a paid Microsoft or Apple certificate yet, so your system asks once before it opens. Only do this with a file you downloaded from this page. [The release page](https://github.com/mirza-n-islam/riwaq/releases/latest) shows the SHA-256 of every file if you want to check it.

- **Windows:** in the blue box choose **More info**, then **Run anyway**.
- **macOS:** drag Riwaq to Applications and open it once. When it is blocked, go to **System Settings, Privacy & Security**, scroll down and choose **Open Anyway**.
- **Android:** open the .apk and allow your browser or file manager to install apps when it asks.

## What it does

- **200+ wallpapers in Full HD, 2K, 4K and 5K.** Calm photographs, and original mosque, prayer rug, pattern and calligraphy artwork. All of them are CC0, and the size the app shows is the size of the file. The phone app has them cut for a phone screen.
- **Painted Light.** 75 painted scenes, each composed once for a computer and once for a phone. There are no words on them, so an ayah, a clock or a note of your own can go on top.
- **Moodboard.** Pick a feeling, a second one if you like, a color and an atmosphere. You get wallpapers that suit them with an ayah or hadith, or pictures only.
- **Widget Studio.** Ayah or hadith, clock, Hijri date, next prayer, weather, days to Ramadan, dhikr counter and a line of your own. On a computer you place them yourself, start from a preset and save your own layouts.
- **Appearance Studio.** Twenty themes, your own colors, card styles, corners, fonts and seven app icons. A theme changes Riwaq and never your wallpaper.
- **Reflection Library.** Every text in the app by topic, with search, its source and, for hadith, its grade.
- **Wallpapers that follow you.** Take turns through a group, follow the light from Fajr to night, or choose pictures for Ramadan, Eid and other days of the Islamic calendar.
- **Download and preview.** See a wallpaper full screen before you use it, and save it with or without an ayah or hadith on it.
- **Bangla and English.** Choose the language of the translations. For ayat there is a modern English by Rowwad Translation Center and the older one by Pickthall. Bangla is set in Tiro Bangla.
- **Your own pictures.** Add them, and they stay on your device.
- **Light.** On a computer the window closes completely, and only a small service that uses under 20 MB (measured on Linux) stays asleep behind it. On Android nothing stays running.

No account and no tracking. Riwaq goes online for one thing only: when you turn on the weather widget, it asks [Open-Meteo.com](https://open-meteo.com) about once an hour. It sends the rough place of the city you chose, nothing about you.

| Moodboard in Bangla | Widgets |
| --- | --- |
| ![Moodboard with Bangla translations](docs/mood.jpg) | ![Clock, Hijri date and an ayah on a wallpaper](docs/widgets.jpg) |
| **Library** | **Themes** |
| ![The wallpaper library with its filters](docs/wallpapers.jpg) | ![Appearance Studio with its themes](docs/appearance.jpg) |

![Riwaq on Android: Discover, the Painted Light shelf and the moods](docs/phone.jpg)

## Status

Version 1.1. It runs on Windows, macOS, Linux and Android. The Android app is tested automatically and needs trying on more phones, so please [open an issue](https://github.com/mirza-n-islam/riwaq/issues) if something looks wrong on yours. Next are a wallpaper creator, controls in the tray and menu bar, and later live wallpapers.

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
| Translation of the meanings of the Qur’an, older English, by choice | Marmaduke Pickthall, public domain |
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
