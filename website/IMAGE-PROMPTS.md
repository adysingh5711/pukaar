# Image prompts (nano-banana)

One prompt per image slot in `lib/content.ts` (`images`). Generate each image,
save it under the target filename in `website/public/mock/` (with backups retained
in `public/mock/camp/` and `public/mock/modern/`), then ensure that slot's `src`
extension is `.jpg` (or `.png` for `og.png`) in `lib/content.ts`.

Site tokens to match: ink `#0a0c0b`, panel `#121513`, off-white `#ececE4`,
paper `#eeeeea`, signal orange `#ff6700`, bronze `#a18863`, muted `#a3a49c`.

References:
- [Logos: Museum of Civil Liberties](https://logos.co/past-present-future/museum-of-civil-liberties) (architectural minimalism, brutalist/modern geometry, deep blacks, high contrast)
- [Offline Zcash](https://offlinezcash.com/) (35 mm black-and-white / silver-gelatin documentary photography, film grain, unposed human interaction, offline peer technology)

---

## Setting 1: Modern Housing & Urban Co-op (Current Active Shoot)

### Style bible (prepend to every prompt)

> Documentary photograph of everyday communal life in a contemporary urban housing co-operative / modern residential complex (board-formed concrete, dark steel framing, timber accents, clean architectural sightlines, minimalist railings, shared utility stations, and residential walkways). Real residents of mixed ages in plain, functional everyday clothes (wool sweaters, chore jackets, dark trousers, cotton shirts, canvas shoes), unposed and natural, no costumes. Shot on a 35 mm full-frame camera with natural or practical architectural light only, silver-gelatin monochrome or deeply muted film tones, authentic grain, honest unretouched skin, calm and dignified mood. Muted palette: deep ink `#0a0c0b`, dark panel `#121513`, soft off-white `#ececE4`, dusty bronze `#a18863`, architectural slate `#a3a49c`. At most one subtle warm amber accent near `#ff6700` (a small practical bulb, indicator lamp, or warm window glow). Deep shadows, rich tonal range. Nothing glossy, nothing staged, no tech-ad look.

Negative list for every image:

- no readable text, no letters, no signage with words
- no logos, no brand marks, no watermark, no UI overlays
- no phone or laptop screen glow on faces
- no warped or extra fingers, no distorted hands, no duplicated people
- no plastic skin, no HDR halos, no lens-flare stars
- no cream-and-terracotta styling
- no slick commercial or tech-ad aesthetic

### 1. Hero scene

- **File:** `public/mock/hero.jpg` · **Aspect:** 16:9 (2400 x 1350)
- **Subject:** A shared exterior walkway or landscaped concrete courtyard of a modern residential housing complex just after dusk. Two pathway lights or minimalist architectural bollard lamps: the near one casts a warm soft glow, the far one is dark and visibly broken/unlit. Two residents walk away from camera, small in frame, toward the unlit fixture.
- **Setting:** Contemporary board-formed concrete and dark steel residential building facade on both sides, one or two lit windows, a shared bicycle rack, architectural planter boxes.
- **Camera:** 35 mm, f/2.8, eye level, 1/60 s, ISO 3200. Practical architectural lighting and dusk ambient light only.
- **Mood:** Quiet, unresolved, the fault is visible and waiting.
- **Composition:** Keep the left 55% and the lower third calm and dark: the headline sits there. Subjects and the unlit fixture positioned in the right half.
- **Palette:** Sky `#2a2d2b` to `#6b6658`, deep shadows `#0a0c0b`, subtle lamp glow near `#ff6700`.

### 2. Broken streetlight in a lane

- **File:** `public/mock/scene-streetlight.jpg` · **Aspect:** 4:5 (1600 x 2000; nearest supported 3:4)
- **Subject:** A sleek minimalist dark metal lamppost or exterior wall-mounted architectural fixture along a modern residential concrete walkway, its lamp dark and malfunctioning, subtle open panel or detached component. No people, or one resident far down the walkway, out of focus.
- **Setting:** Minimalist board-formed concrete walls of the residential block, linear architectural drainage channel along the pavement, a tree branch crossing the top edge.
- **Camera:** 50 mm, f/4, low angle looking up at the fixture, blue hour twilight.
- **Mood:** Matter-of-fact, a maintenance issue in a shared modern space.
- **Palette:** `#0a0c0b` walls in deep shadow, twilight sky `#4a4b45`, subtle bronze `#a18863`.

### 3. Shared courtyard with a water tap

- **File:** `public/mock/scene-courtyard.jpg` · **Aspect:** 3:2 (2400 x 1600)
- **Subject:** The shared ground-floor courtyard or garden terrace of a modern housing co-op. A minimalist stainless steel outdoor water station or utility tap fixture with a metal bucket or watering can under it, a small puddle showing the tap drips.
- **People and wardrobe:** One resident in a casual linen shirt or dark sweater and trousers checks or fills a bucket from the tap, three-quarter back view.
- **Camera:** 35 mm, f/5.6, chest height, soft overcast morning light.
- **Mood:** Ordinary routine around a small, nagging fault.
- **Palette:** Architectural concrete `#a3a49c`, deep shadows `#121513`, metal rim catching light `#ececE4`, one subtle warm accent `#ff6700`.

### 4. Residents confirm the fix

- **File:** `public/mock/resident-confirm.jpg` · **Aspect:** 4:5 (1600 x 2000; nearest supported 3:4)
- **Subject:** Two residents beside the repaired modern water fixture in the housing co-op courtyard or utility alcove. One resident tests the dry, repaired tap with one hand. The other holds an open laptop angled away from the camera or a phone held naturally at chest height with an unlit screen. They are confirming the fix in conversation.
- **People and wardrobe:** A woman in her 30s-40s in a dark wool cardigan/sweater, a young man in a chore jacket and cotton t-shirt. Natural candid expressions, mid-conversation.
- **Camera:** 50 mm, f/2.2, eye level, late afternoon architectural side light. Screen faces away from camera.
- **Mood:** Careful, a small act of agreement between neighbours.
- **Palette:** Muted skin and dark textiles `#a18863`, background concrete `#121513`.
- **Extra negatives:** no readable screen, no hands merging with the laptop or phone.

### 5. Steward at work

- **File:** `public/mock/steward-at-work.jpg` · **Aspect:** 3:2 (2400 x 1600)
- **Subject:** A community steward / facility volunteer crouched beside the residential utility station, replacing a valve washer with an adjustable wrench in one hand and the replacement washer in the other. A compact canvas tool roll open on the concrete floor.
- **People and wardrobe:** A person in their 30s in a practical dark work shirt with rolled sleeves, work trousers, boots or work shoes.
- **Camera:** 35 mm, f/4, low angle at tap height, directional morning sunlight with crisp architectural shadows.
- **Mood:** Competent, unhurried. The work is done. The claim comes next.
- **Palette:** Steel highlights `#ececE4`, shadow `#0a0c0b`, worn bronze `#a18863`.
- **Extra negatives:** tools must be correct and held naturally.

### 6. Community meeting

- **File:** `public/mock/community-meeting.jpg` · **Aspect:** 21:9 (2400 x 1028; nearest supported 16:9)
- **Subject:** Eight to ten residents meet in a modern communal room, shared workshop, or covered concrete pavilion in the evening, seated on contemporary wood and metal chairs in a loose circle around a simple table. One warm pendant light overhead. One resident speaks, the others listen attentively.
- **People and wardrobe:** Mixed ages, everyday contemporary attire (sweaters, coats, scarves).
- **Camera:** 28 mm, f/2.8, wide angle from just outside the circle, pendant lamp as key light.
- **Mood:** Neighbours with no server between them.
- **Composition:** Wide band. Keep the subjects in the middle 60% of the height so the crop works at all widths.
- **Palette:** Pendant lamp warm glow `#ff6700` to `#ececE4`, surroundings `#0a0c0b`.

### 7. Texture / background art

- **File:** `public/mock/texture.jpg` · **Aspect:** 1:1 (1200 x 1200), tileable
- **Subject:** Close-up macro of modern board-formed architectural concrete or smooth cast concrete wall with subtle natural aggregate texture and faint, delicate pencil-drawn floor plan or isometric architectural grid lines. No figures.
- **Camera:** Flat, front-on macro, even diffuse lighting.
- **Mood:** Quiet architectural surface. It shows at 7 to 12% opacity behind the install section.
- **Palette:** Near-monochrome, deep slate `#121513` to muted concrete `#a3a49c`.
- **Extra negatives:** no readable text, no strong vignetting, seamless tileable pattern.

### 8. Open Graph image

- **File:** `public/mock/og.png` · **Aspect:** 1.91:1 (1200 x 630; nearest supported 16:9)
- **Subject:** The modern housing walkway at dusk (as in prompt 1), cropped wide, with the unlit architectural lamppost on the right third and two distant residents walking away, and the left half dark, clean, and empty for title and logo overlay.
- **Camera:** 35 mm, f/2.8, eye level, practical light.
- **Palette:** `#0a0c0b` dominant, one warm architectural light near `#ff6700`.
- **Negatives:** Shared negatives.

---

## Setting 2: Dhun Camp Setting (Preserved in `public/mock/camp/`)

### Style bible

> Documentary photograph of everyday life at Dhun Camp, a small shared residential site in South Asia: low concrete and tin-roof houses, narrow lanes, a shared washroom block, hand pumps, water tanks, washing lines, neem trees, a few bicycles. Real residents of mixed ages in plain everyday clothes (cotton kurtas, salwar suits, shirts, sweaters, sandals), no costumes, no posing for the camera. Shot on a 35 mm full-frame camera with natural or practical light only, slight film grain, honest unretouched skin, calm and dignified mood. Muted palette: near-black `#0a0c0b`, soft off-white `#ececE4`, dusty bronze `#a18863`, grey-green `#a3a49c`. At most one small warm accent near `#ff6700` (a lamp, a scarf, a bucket). Deep shadows. Nothing glossy, nothing staged, no tech-ad look.

*(Full prompts for Setting 2 preserved as documented in Git commit history and files in `public/mock/camp/`.)*
