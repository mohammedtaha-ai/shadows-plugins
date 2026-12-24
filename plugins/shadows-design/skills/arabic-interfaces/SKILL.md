---
name: arabic-interfaces
description: Build Arabic and right-to-left interfaces that read as if Arabic came first - direction, type, numbers, forms, mixed text. Use when a screen shows Arabic, RTL or bilingual content.
---

- **Direction belongs to the content.** `dir="rtl"` on the page or the region; `dir="auto"` on anything a
  person typed. Lay out with logical properties (`margin-inline-start`, `ps-4`, `text-start`), never left
  and right.
- **Mirror meaning, not everything.** Back and next arrows, progress and drawers flip. Clocks, media
  controls, logos, charts' time axis, code and phone numbers do not.
- **Type.** An Arabic face drawn for screens (IBM Plex Sans Arabic, Noto Sans Arabic, Tajawal, Cairo) beside a
  Latin one of the same weight. Arabic needs more line height (1.6 to 1.8) and about a pixel more size. No
  letter spacing, ever: it breaks the joins. No faux bold or italic.
- **Numbers.** Choose Latin or Arabic-Indic digits once for the product, and accept both in every input.
  Format with `Intl` and `ar`, and set the calendar on purpose.
- **Mixed lines.** Isolate the Latin part with `<bdi>` or `unicode-bidi: isolate`, so a phone number, a file
  name or punctuation stays where it belongs.
- **Search and sort.** Treat أ إ آ ا, ة ه and ي ى as the same when searching, and ignore the diacritics.
- **Words.** Write the Arabic first, short and spoken. A translated sentence is longer and sounds it.
- **Check it** with a real long name, a number inside a sentence, an English product name, and at 390 px.
