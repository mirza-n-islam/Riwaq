# Riwaq رواق

A quieter space for your digital life: Islamic wallpapers, sourced ayat and hadith, and small widgets, for desktop and Android.

- **149 wallpapers, none smaller than 2560 × 1440.** Calm photographs, and original mosque, prayer rug, pattern and calligraphy artwork. All of them are CC0, and the size the app shows is the size of the file.
- **Moodboard.** Pick a color and a feeling. You get wallpapers in that color with an ayah or hadith for that feeling.
- **Your own pictures.** Add them, and they stay on your device.
- **Widgets.** Ayah or hadith, clock, Hijri date, next prayer, days to Ramadan, dhikr counter and a line of your own. Turn each one on or off.
- **Themes.** Fourteen to start with, or make your own on the desktop and share it as a small file.
- **Light.** On a computer the window closes completely, and only a small service of about 7 MB (measured on Linux) stays asleep behind it. On Android nothing stays running.

No account and no tracking. The Android app does not even ask for internet access.

## Status

Early. The Linux app is tested. The Android app is built and tested automatically, and needs trying on more phones. Windows and macOS builds come from GitHub Actions and need testers. Live wallpapers are planned.

## How it is built

| Part | What it does |
| --- | --- |
| `crates/service` | Sets the wallpaper and draws the widgets on it, then sleeps. The only part that stays running. |
| `crates/desktop` | The window, made with Tauri 2. It edits the settings and quits when you close it. |
| `crates/core` | Settings, sourced texts, Hijri dates and prayer times for the desktop. |
| `android` | The Android app, in Kotlin with no added libraries: wallpaper, home screen widget and daily change. |
| `content` | Texts, fonts and wallpapers. `wallpapers` is for computers, `phone` is for phones. |
| `design` | The interface as it was designed. `tools/ui.py` turns it into the pages both apps show. |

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

The words live in `content/texts.json`. They were copied from published datasets, not typed or generated, and every one carries its reference. If you find a mistake, please open an issue and name the source. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

- Code: [MIT](LICENSE).
- Artwork and photographs: CC0 1.0.
- Fonts: SIL Open Font License 1.1.
- The English translations of the Qur’an and hadith belong to their translators and publishers. They are quoted here with their source and are **not** covered by the MIT licence. Check their terms before you reuse them.

Details are in [CREDITS.md](CREDITS.md).
