# Design notes

Two reference pages from the Logos ecosystem were studied on 5 Nov 2026:
offlinezcash.com and logos.co/past-present-future/museum-of-civil-liberties.
Pukaar borrows their language. It copies no text, images or logos from them.

## What both pages share

- Near-black ground (#0a0c0b, #000) with a warm off-white ink (#ececE4).
- Display serif at very large sizes with tight negative tracking
  (Instrument Serif on Offline Zcash, Rhymes Display on the museum page).
- Public Sans for reading text, Fira Code for small labels, buttons and
  source lines, set at 10 to 12 px with wide letter spacing.
- Pill buttons with a 1 px hairline border. On hover the pill fills with a
  signal colour and rises 2 px.
- A fixed film-grain layer (SVG turbulence, overlay blend, about 5% opacity).
- Photos in grayscale or low saturation, slightly darkened, so type sits on
  top. Hover brings back a little colour and scales the image by 2%.
- Long single pages. Sections reveal with a short rise (opacity plus 14 to
  24 px of travel, about 0.9 s). A reduced-motion query turns all of it off.

## Offline Zcash

- Hero: full-bleed monochrome crowd photo, centred serif headline with a
  blinking block cursor, a three-dot timeline under it, "scroll" in mono.
- Fixed header in three columns: mark left, a segmented pill nav centred,
  a GitHub pill right. Translucent, with a backdrop blur.
- Pinned, sideways storytelling for "how it works", with a 02 / 03 counter.
- Steps numbered with a huge faint serif numeral (01, 02...).

## Museum of Civil Liberties

- Ledger rows: a large serif year in a left column, a mono category with a
  colour square under it, sans body text on the right, a bronze (#a18863)
  mono source line.
- Sticky section band and a thin scroll progress line across the top.
- Exhibits shown in glass "vitrines" with hairline borders and corner dots.
- Footer: a row of outline pills in mono capitals, nothing else.

## What Pukaar takes

| Borrowed | Where it shows up |
|---|---|
| Ink and off-white ground, grain layer | Global tokens in `app/globals.css` |
| Instrument Serif, Public Sans, Fira Code | `app/layout.tsx` via next/font |
| Pill nav, pill buttons, signal fill on hover | `Header`, `Button` |
| Blinking cursor on a record that stays open | Hero call card |
| Ledger rows with big serif left column | The problem section, the event log |
| Faint serif step numerals, pinned panel | How a fix gets closed |
| Vitrine frame with corner dots | Every app screenshot (`Shot`) |
| Grayscale scene photos, colour on hover | `Scene` |
| Scroll progress line | `Header` (CSS scroll timeline) |

## What Pukaar changes

- The signal colour is Pukaar's bell orange (#ff6700) from its own logo,
  used sparingly. Bronze (#a18863) marks sources and metadata.
- A light theme the references lack: cool paper (#eeeeea), not cream.
  The site follows the system setting.
- No all-caps eyebrow over every heading. Labels sit in a left gutter in
  lowercase mono, and only where they carry information.
- The app screenshots stay in colour. They are the product.
