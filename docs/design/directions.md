# Design directions (P44 T44.1)

Three candidate directions for Halogen's design system. Each renders the same three pages of The Forge's panel (the Posts list, the Post edit form and the dashboard) in light and dark, at desktop and phone widths, so they can be compared like with like. Nothing in Halogen changes until the maintainer chooses one (T44.2, D39).

| Direction | Principle | Accent | Fonts | Density | Brief | Specimen |
|---|---|---|---|---|---|---|
| Precision | Neutral graphite, hairline borders, one cool accent, compact | Forge cobalt `#3654d5` / `#4366e8` | Inter, JetBrains Mono | 13 px text, 32 px controls | [precision.md](directions/precision.md) | [precision.html](specimens/precision.html) |
| Editorial | Warm paper surfaces, a serif for headlines, soft shadows, comfortable | Deep teal `#0A626A` / `#69BABF` | Newsreader, Inter, JetBrains Mono | 14 px text, 38 px controls | [editorial.md](directions/editorial.md) | [editorial.html](specimens/editorial.html) |
| Glow | Cool surfaces framed by a warm-charcoal sidebar, an amber signature used sparingly | Amber `#ff8a1c` / `#ffa040` | Space Grotesk, Inter, JetBrains Mono | 14 px text, 36 px controls | [glow.md](directions/glow.md) | [glow.html](specimens/glow.html) |

All three directions share the following:
- Every text pair passes 4.5:1 and every boundary and focus ring passes 3:1, in both themes, computed by script.
- Controls grow to 44 px on a coarse pointer.
- Reduced motion turns animation off.
- Dialogs become bottom drawers below 640 px.
- Overlays dim without blur.
- axe reports no violations on any specimen state.

Each brief says how its direction answers the v1 audit's DS-01 to DS-13 (`docs/research/v1-audit-2026-12-04.md`, section 4.3).
