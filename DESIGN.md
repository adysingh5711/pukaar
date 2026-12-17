---
name: Pukaar
description: Design tokens of the Pukaar Basecamp plugin UI, taken from the token block in modules/pukaar_ui/Main.qml.
colors:
  primary: "#ed7b58"
  on-primary: "#171717"
  primary-hover: "#f08b6c"
  primary-off: "#efddd7"
  primary-off-dark: "#3d2b25"
  accent: "#b2401c"
  accent-dark: "#ed7b58"
  accent-bg: "#f3e1db"
  accent-bg-dark: "#46332e"
  page: "#f1f1f1"
  page-dark: "#171717"
  page-end: "#ebebeb"
  page-end-dark: "#141414"
  panel: "#fafafa"
  panel-dark: "#1c1c1c"
  card: "#ffffff"
  card-dark: "#262626"
  control: "#ececec"
  control-dark: "#2f2f2f"
  border: "#d6d6d6"
  border-dark: "#434343"
  text: "#171717"
  text-dark: "#ffffff"
  text-muted: "#5a5a5a"
  text-muted-dark: "#a4a4a4"
  text-faint: "#737373"
  text-faint-dark: "#969696"
  danger: "#c4283c"
  danger-dark: "#ff7a8a"
  danger-bg: "#f6dde0"
  danger-bg-dark: "#493336"
  reported: "#8a6400"
  reported-dark: "#f0cf65"
  reported-bg: "#ede7d7"
  reported-bg-dark: "#464130"
  progress: "#0a5fb8"
  progress-dark: "#6cb8ff"
  progress-bg: "#d8e6f4"
  progress-bg-dark: "#313d49"
  awaiting: "#6a3fd0"
  awaiting-dark: "#b9a2ff"
  awaiting-bg: "#e8e1f8"
  awaiting-bg-dark: "#3d3a49"
  resolved: "#16794a"
  resolved-dark: "#6fe0a8"
  resolved-bg: "#daeae2"
  resolved-bg-dark: "#31443b"
  closed: "#566174"
  closed-dark: "#98a4bd"
  closed-bg: "#e4e6e9"
  closed-bg-dark: "#383a3e"
  shadow: "#0000002e"
  shadow-dark: "#00000080"
  scrim: "#0000004d"
  scrim-dark: "#00000066"
typography:
  hero:
    fontFamily: "system-ui"
    fontSize: 40px
    fontWeight: 600
    letterSpacing: -0.8px
  h1:
    fontFamily: "system-ui"
    fontSize: 28px
    fontWeight: 600
  fingerprint:
    fontFamily: "monospace"
    fontSize: 26px
    fontWeight: 500
    letterSpacing: 0.5px
  brand:
    fontFamily: "system-ui"
    fontSize: 22px
    fontWeight: 600
  h2:
    fontFamily: "system-ui"
    fontSize: 20px
    fontWeight: 600
  title:
    fontFamily: "system-ui"
    fontSize: 18px
    fontWeight: 600
  h3:
    fontFamily: "system-ui"
    fontSize: 16px
    fontWeight: 600
  lead:
    fontFamily: "system-ui"
    fontSize: 15px
    fontWeight: 400
  body:
    fontFamily: "system-ui"
    fontSize: 14px
    fontWeight: 400
  body-medium:
    fontFamily: "system-ui"
    fontSize: 14px
    fontWeight: 500
  body-strong:
    fontFamily: "system-ui"
    fontSize: 14px
    fontWeight: 600
  small:
    fontFamily: "system-ui"
    fontSize: 13px
    fontWeight: 400
  small-medium:
    fontFamily: "system-ui"
    fontSize: 13px
    fontWeight: 500
  small-strong:
    fontFamily: "system-ui"
    fontSize: 13px
    fontWeight: 600
  caption:
    fontFamily: "system-ui"
    fontSize: 12px
    fontWeight: 500
  caption-strong:
    fontFamily: "system-ui"
    fontSize: 12px
    fontWeight: 600
  mono-caption:
    fontFamily: "monospace"
    fontSize: 12px
    fontWeight: 400
rounded:
  panel: 20px
  card: 14px
  nav: 12px
  ctl: 10px
  chip: 9px
  tag: 7px
  box: 6px
spacing:
  inset: 12px
  gutter: 12px
  pad: 14px
  row: 8px
  nav: 2px
  sidebar: 220px
  rail: 56px
  nav-item: 40px
components:
  window:
    backgroundColor: "{colors.page}"
    textColor: "{colors.text}"
  window-dark:
    backgroundColor: "{colors.page-dark}"
    textColor: "{colors.text-dark}"
  window-end:
    backgroundColor: "{colors.page-end}"
    textColor: "{colors.text}"
  window-end-dark:
    backgroundColor: "{colors.page-end-dark}"
    textColor: "{colors.text-dark}"
  panel:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.text}"
    rounded: "{rounded.panel}"
    padding: 20px
  panel-dark:
    backgroundColor: "{colors.panel-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.panel}"
    padding: 20px
  elevation:
    backgroundColor: "{colors.shadow}"
    rounded: "{rounded.panel}"
  elevation-dark:
    backgroundColor: "{colors.shadow-dark}"
    rounded: "{rounded.panel}"
  scrim:
    backgroundColor: "{colors.scrim}"
  scrim-dark:
    backgroundColor: "{colors.scrim-dark}"
  divider:
    backgroundColor: "{colors.border}"
    height: 1px
  divider-dark:
    backgroundColor: "{colors.border-dark}"
    height: 1px
  card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.card}"
    padding: "{spacing.pad}"
  card-dark:
    backgroundColor: "{colors.card-dark}"
    textColor: "{colors.text-dark}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.card}"
    padding: "{spacing.pad}"
  card-hover:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text}"
  card-hover-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-dark}"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.ctl}"
    padding: 6px 14px
    height: 36px
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.on-primary}"
  button-primary-disabled:
    backgroundColor: "{colors.primary-off}"
  button-primary-disabled-dark:
    backgroundColor: "{colors.primary-off-dark}"
    textColor: "{colors.accent-dark}"
  button-default:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.ctl}"
    padding: 6px 14px
    height: 36px
  button-default-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-dark}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.ctl}"
    padding: 6px 14px
    height: 36px
  button-danger:
    backgroundColor: "{colors.danger-bg}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.ctl}"
    padding: 6px 14px
    height: 36px
  button-danger-dark:
    backgroundColor: "{colors.danger-bg-dark}"
    textColor: "{colors.danger-dark}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.ctl}"
    padding: 6px 14px
    height: 36px
  input-field:
    backgroundColor: "{colors.page}"
    textColor: "{colors.text}"
    typography: "{typography.body}"
    rounded: "{rounded.ctl}"
    padding: 6px 10px
    height: 36px
  input-field-dark:
    backgroundColor: "{colors.page-dark}"
    textColor: "{colors.text-dark}"
    typography: "{typography.body}"
    rounded: "{rounded.ctl}"
    padding: 6px 10px
    height: 36px
  input-placeholder:
    textColor: "{colors.text-faint}"
  input-placeholder-dark:
    textColor: "{colors.text-faint-dark}"
  checkbox-checked:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.box}"
    size: 18px
  segmented:
    backgroundColor: "{colors.page}"
    textColor: "{colors.text-muted}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.nav}"
    height: 36px
  segmented-dark:
    backgroundColor: "{colors.page-dark}"
    textColor: "{colors.text-muted-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.nav}"
    height: 36px
  segmented-selected:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text}"
    rounded: "{rounded.chip}"
    padding: 0px 12px
    height: 28px
  segmented-selected-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.chip}"
    padding: 0px 12px
    height: 28px
  nav-item:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.text-muted}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.nav}"
    padding: 0px 12px
    height: "{spacing.nav-item}"
  nav-item-dark:
    backgroundColor: "{colors.panel-dark}"
    textColor: "{colors.text-muted-dark}"
    typography: "{typography.body-medium}"
    rounded: "{rounded.nav}"
    padding: 0px 12px
    height: "{spacing.nav-item}"
  nav-item-current:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text}"
  nav-item-current-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-dark}"
  nav-count:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.caption-strong}"
    rounded: 10px
    height: 20px
  tooltip:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.tag}"
  tooltip-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.tag}"
  status-chip-reported:
    backgroundColor: "{colors.reported-bg}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-reported-dark:
    backgroundColor: "{colors.reported-bg-dark}"
    textColor: "{colors.reported-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-progress:
    backgroundColor: "{colors.progress-bg}"
    textColor: "{colors.progress}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-progress-dark:
    backgroundColor: "{colors.progress-bg-dark}"
    textColor: "{colors.progress-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-awaiting:
    backgroundColor: "{colors.awaiting-bg}"
    textColor: "{colors.awaiting}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-awaiting-dark:
    backgroundColor: "{colors.awaiting-bg-dark}"
    textColor: "{colors.awaiting-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-resolved:
    backgroundColor: "{colors.resolved-bg}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-resolved-dark:
    backgroundColor: "{colors.resolved-bg-dark}"
    textColor: "{colors.resolved-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-closed:
    backgroundColor: "{colors.closed-bg}"
    textColor: "{colors.closed}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  status-chip-closed-dark:
    backgroundColor: "{colors.closed-bg-dark}"
    textColor: "{colors.closed-dark}"
    typography: "{typography.small-medium}"
    rounded: "{rounded.chip}"
    height: 22px
  role-chip:
    backgroundColor: "{colors.control}"
    textColor: "{colors.text-muted}"
    typography: "{typography.caption}"
    rounded: "{rounded.tag}"
  role-chip-dark:
    backgroundColor: "{colors.control-dark}"
    textColor: "{colors.text-muted-dark}"
    typography: "{typography.caption}"
    rounded: "{rounded.tag}"
  role-chip-owner:
    backgroundColor: "{colors.accent-bg}"
    textColor: "{colors.accent}"
  role-chip-owner-dark:
    backgroundColor: "{colors.accent-bg-dark}"
  flash-info:
    backgroundColor: "{colors.accent-bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flash-info-dark:
    backgroundColor: "{colors.accent-bg-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flash-error:
    backgroundColor: "{colors.danger-bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flash-error-dark:
    backgroundColor: "{colors.danger-bg-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flash-warning:
    backgroundColor: "{colors.reported-bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flash-warning-dark:
    backgroundColor: "{colors.reported-bg-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.card}"
    padding: 14px 18px
  flag-line:
    backgroundColor: "{colors.card}"
    textColor: "{colors.danger}"
    typography: "{typography.caption}"
  flag-line-dark:
    backgroundColor: "{colors.card-dark}"
    textColor: "{colors.danger-dark}"
    typography: "{typography.caption}"
  warning-text:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.reported}"
  warning-text-dark:
    backgroundColor: "{colors.panel-dark}"
    textColor: "{colors.reported-dark}"
  success-text:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.resolved}"
  success-text-dark:
    backgroundColor: "{colors.panel-dark}"
    textColor: "{colors.resolved-dark}"
  link:
    backgroundColor: "{colors.card}"
    textColor: "{colors.accent}"
    typography: "{typography.small-strong}"
  link-dark:
    backgroundColor: "{colors.card-dark}"
    textColor: "{colors.accent-dark}"
    typography: "{typography.small-strong}"
---

## Overview

Pukaar is a QML plugin that runs inside Logos Basecamp. All of its UI lives in one file, `modules/pukaar_ui/Main.qml`. The token block at the top of that file is the only place that spells out a colour or a size. It holds `lightTokens`, `darkTokens`, `radii`, `gaps`, `sizes` and `motion`. The components read those tokens, and the root `palette` maps them onto Qt's palette roles so that host styles never show through.

The dark scheme follows the Logos design system that Basecamp uses. The light scheme uses the same roles on white, with a darker accent so that the accent can be read as text. The app picks the scheme from the system setting (`Application.styleHints.colorScheme`) and switches live.

## Colors

Each colour token without a suffix is the light value. A `-dark` suffix marks the dark value of the same role. `primary`, `on-primary` and `primary-hover` have one value in both schemes, so they have no `-dark` twin.

- **primary** (`fill`): the one main action on a screen, the checked checkbox, the sidebar count pill and the chip that asks the reporter to check a fix. `on-primary` (`ink`) is the text and icon colour on it.
- **primary-hover**: primary tinted 12% toward white. **primary-off**: the fill of a disabled primary button, a 16% accent wash over the panel colour.
- **accent**: links, the current sidebar icon and the keyboard focus ring (`focus` is the same value). **accent-bg**: a 16% accent wash over the card colour, used by the info banner and the super admin role chip.
- **page** (`bg`) to **page-end** (`bg2`): the window gradient, top to bottom. `page` is also the fill of text fields, combo boxes and segmented controls (`field`).
- **panel** (`s1`, `well`): the floating sidebar and panels. **card** (`s2`): cards. **control** (`s3`): default buttons, hover and selected fills, tooltips and avatars.
- **border**: hairlines, panel and card outlines, dividers.
- **text** (`t1`), **text-muted** (`t2`) for secondary text, **text-faint** (`t3`) for placeholders, disabled text and control outlines.
- **danger**: errors, warning flags and the danger button. **danger-bg** is its 16% wash over the card colour.
- **reported**, **progress**, **awaiting**, **resolved**, **closed**: the five issue stage groups. Each has a `-bg` wash (16% over the card colour) for chips. `reported` is also the warning colour (`warn`) and the "connecting" status dot. `resolved` is the "ok" status dot.
- **shadow** and **scrim**: translucent black. QML writes them as `#AARRGGBB`. This file writes them as CSS `#RRGGBBAA`.

The `-bg` washes, `primary-hover` and `primary-off` are computed in QML with `Qt.tint`. The hex values here are those results.

Some text pairs in the app measure under 4.5:1. The component tokens leave these pairs out:

- Light placeholder on the field: 4.20:1.
- Light `reported` on `reported-bg`: 4.36:1. Light `resolved` on `resolved-bg`: 4.36:1. These are status chips.
- Light `danger` on `danger-bg`: 4.40:1. This is the danger button.
- Light `accent` on `primary-off`: 4.39:1. This is the disabled primary button.
- `accent-dark` on `accent-bg-dark`: 4.27:1. This is the dark super admin chip.

## Typography

Text uses the application's default system font (read through `FontMetrics`), written here as `system-ui`. Codes, keys and fingerprints use `monospace`. Hindi text falls back to whatever Devanagari font the system has.

Sizes are the mockup pixel sizes. At run time each one is scaled by `system font size / 14`, so the 14 px body always matches the user's system font size. Weights in use are 400, 500 (`Font.Medium`), 600 (`Font.DemiBold`) and 700 (only for cover monograms, not a token here).

- **hero**: the community name on Home. **h1**: page titles. **brand**: the "Pukaar" wordmark in the sidebar. **h2**: Home section titles. **title**: the Notifications and chat headers. **h3**: section titles and project card names.
- **fingerprint**: the large key that a person reads aloud. **mono-caption**: a small key in a row.
- **lead**: the Home greeting. **body**: default text and field input. **body-medium**: default buttons and sidebar labels. **body-strong**: primary buttons and issue card text.
- **small**: help text and ledes. **small-medium**: chips, segmented options and tooltips. **small-strong**: links.
- **caption**: role chips, place lines and warning flags. **caption-strong**: the sidebar count pill.

## Layout

- The sidebar is a floating panel, `inset` (12 px) from the window edge. An open sidebar is `sidebar` (220 px) wide. A collapsed sidebar is `rail` (56 px) wide. Below 1100 px the sidebar collapses to the rail. Below 930 px it opens over the content.
- `gutter` (12 px) separates panels and board columns. `pad` (14 px) is the inner padding of a card. `row` (8 px) separates the rows inside a card. `nav` (2 px) separates sidebar items, and each item is `nav-item` (40 px) high.
- The board has four columns 160 px wide. The issue pane is 400 px wide. When the window cannot fit both, the pane replaces the board.
- The narrowest project card is 280 px, and a row holds three cards at most.
- Every control is at least 36 px high, the minimum touch target.

## Elevation & Depth

Depth comes from colour steps more than shadows: page, then panel, then card, then control. Only the floating sidebar draws a shadow (`Elevation`): three rounded layers of `shadow`, offset 2, 4 and 6 px down, spread 4, 8 and 12 px, at 25%, 12.5% and 8.3% opacity. The overlaid sidebar puts `scrim` over the rest of the window.

## Shapes

- **panel** (20 px): the sidebar and panels. **card** (14 px): cards, banners and Home rows. **nav** (12 px): sidebar items and the segmented control.
- **ctl** (10 px): buttons, fields, combo boxes and icon tiles. **chip** (9 px): status chips and segmented options.
- **tag** (7 px): role chips, tooltips and icon buttons. **box** (6 px): checkboxes and combo box options.
- Avatars and the person chip are fully round. The sidebar count pill uses a 10 px radius on a 20 px height.

## Components

- **Buttons** (`FramedButton`): primary, default, danger and ghost kinds, plus a quiet row action. Ghost and quiet buttons have no fill until hovered, then use `control`. The default button hover is `control` tinted 18% toward `text`. The danger hover is a 24% danger wash. A pressed button scales to 97% over 100 ms.
- **Fields and combo boxes** (`FramedField`, `FramedCombo`): `page` fill, 1 px `text-faint` outline, 2 px `accent` ring on focus. A disabled field uses `panel` and a `border` outline.
- **Checkbox** (`FramedCheck`): 18 px. A checked box has a `primary` fill and an `on-primary` tick.
- **Segmented control** (`Segmented`): the selected option is lifted to `control`.
- **Sidebar item** (`NavItem`): the current item gets a sliding `control` highlight and an `accent` icon.
- **Status chip** (`StatusChip`): one per stage group, a 13 px icon and wrapped text.
- **Flash banner** (`Flash`): info, error and warning tones. The icon and the bold lead sentence use the tone colour, and the body text uses `text`.
- **Links** (`LinkButton`): `accent` text. A place code link also has a dotted underline.
- **Motion**: colour changes ease out (`OutCubic`) over 160 ms. Sidebar hover uses 120 ms. The Notifications panel fades in and scales up from 95% over 220 ms. The issue pane slides in over 220 ms and out over 160 ms.

## Do's and Don'ts

- Do take every colour and size from the token block in `Main.qml`. Do not write a hex value or a pixel size inside a component.
- Do use `primary` for one main action per view. Use the default or ghost kind for the rest.
- Do show a disabled control with the `text-faint` text and the `panel` or `primary-off` fill. Do not use opacity for it.
- Do check every new screen in both the light and the dark scheme.
- Do not use orange for an issue stage other than Reported.
- Do let labels wrap instead of eliding them, so that long and Hindi labels stay whole.
