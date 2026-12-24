# Helping with Riwaq

Thank you. Small, focused changes are easiest to review.

## Religious texts

These rules come before everything else.

- Never write, paraphrase or generate an ayah or a hadith. Add the published source file to `content/sources`, pick the text in `tools/texts.py`, run it, and name the source.
- Give the reference: surah and verse, or the collection and hadith number.
- Keep the Arabic exactly as it is in the source.
- Say so in the pull request when a text is only part of a longer one.
- A knowledgeable person should check which texts are shown for which feeling. If you can do that, please open an issue.

## Wallpapers

- Only your own work, or pictures under CC0 or in the public domain. Link the source and its licence.
- No people, no anime or cartoon characters, no games or films, and no decorative use of Qur’an text that would be disrespectful.
- Desktop pictures are 16:9 and phone pictures are 9:16.

## Themes

- Make one in Appearance Studio, choose to export it, and add the file to `themes` as `your-theme-name.riwaq-theme.json`.
- `label` is the name people see and `by` is yours. A theme holds colors only.
- Text must be easy to read on it. Add a screenshot to the pull request.

## Code

- Riwaq must stay light. A change that keeps something running in the background needs a measurement of memory and processor use.
- Nothing may be sent anywhere without the person asking for it.
- Run `cargo test` and, for Android, `gradle testDebugUnitTest lintDebug`.
- To change a page, edit the files in `design` and run `python3 tools/ui.py design`.
