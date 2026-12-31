# Privacy

Last changed on 31 December 2026, for version 1.2.0.

Riwaq has no account, no ads, no tracking and no server of its own. The makers of Riwaq receive nothing from the app.

## What stays on your device

Your wallpapers, favorites, collections, mood, notes, dhikr count, city, answers to the first questions and settings are saved on your device only. Pictures you add are copied into Riwaq's own folder and are never sent anywhere. On Android, from version 1.1.1, they are also left out of Google's app backup.

On a computer they are in this folder:

| System | Folder |
| --- | --- |
| Windows | `%LOCALAPPDATA%\io.github.mirza-n-islam.riwaq` |
| macOS | `~/Library/Application Support/Riwaq` |
| Linux | `~/.local/share/riwaq` |

Delete that folder to delete everything Riwaq remembers. On Android, clear the app's storage or uninstall it.

## When Riwaq goes online

Only for the weather widget, which is off until you turn it on. While it is on, Riwaq asks [Open-Meteo.com](https://open-meteo.com) for the weather about once an hour. It sends the place of the city you chose, rounded to about ten kilometres, and the name Riwaq. As with any website, Open-Meteo can see your internet address. [Its own terms](https://open-meteo.com/en/terms) say how it handles that. Turn the widget off and the requests stop.

On Windows, the installer may download Microsoft's WebView2 if your computer does not have it.

## What Riwaq asks permission for

- **Android:** internet for the weather widget, setting the wallpaper, and starting again after a restart so that the widget stays right.
- **Location:** never. You choose your city from a list.

## Downloads and this page

The files, this page and the issues are on GitHub, which has [its own privacy statement](https://docs.github.com/site-policy/privacy-policies/github-privacy-statement). What you write in an issue is public, so please leave out personal details.

## Changes and questions

Changes to this page are kept in its [history](https://github.com/mirza-n-islam/Riwaq/commits/main/PRIVACY.md). Questions are welcome in [an issue](https://github.com/mirza-n-islam/Riwaq/issues/new/choose), or privately through [this form](https://github.com/mirza-n-islam/Riwaq/security/advisories/new).
