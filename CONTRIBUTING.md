# Helping with Riwaq

Thank you. Small, focused changes are easiest to review.

## Religious texts

These rules come before everything else.

- Never write, paraphrase or generate an ayah or a hadith. Copy it from a published source and name that source.
- Give the reference: surah and verse, or the collection and hadith number.
- Keep the Arabic exactly as it is in the source.
- Say so in the pull request when a text is only part of a longer one.
- A knowledgeable person should check which texts are shown for which feeling. If you can do that, please open an issue.

## Wallpapers

- Only your own work, or pictures under CC0 or in the public domain. Link the source and its licence.
- No people, no anime or cartoon characters, no games or films, and no decorative use of Qur’an text that would be disrespectful.
- Desktop pictures are 16:9 and phone pictures are 9:16.

## Code

- Riwaq must stay light. A change that keeps something running in the background needs a measurement of memory and processor use.
- Nothing may be sent anywhere without the person asking for it.
- Run `cargo test` and, for Android, `gradle testDebugUnitTest lintDebug`.
- To change a page, edit the files in `design` and run `python3 tools/ui.py design`.
