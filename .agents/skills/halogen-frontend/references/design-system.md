# Tokens, patterns and themes

Every renderer uses the CSS in `packages/core/css/` (D45). Document token changes in `docs/customization/design-tokens.md` and changes to public selectors under `#css-hooks` on that page.

| File | What it holds |
|---|---|
| `tokens.css` | Every value, as a variable: light under `:root`, dark under `.dark`, the densities, the coarse pointer |
| `preset.css` | Tailwind's theme over the tokens, the breakpoints, the utilities and the patterns' imports |
| `patterns/*.css` | One file per composition that no component of the registry has, as `sticky-action-bar.css` or `record-row.css` |
| `contrast.json` | The pairs that must hold a contrast |
| `theme-contract.json` | The tokens and the hooks of the theme contract, under its version |
| `fonts.css` | The faces, served from the bundle |
| `plugin.css` | The entry of a plugin's own stylesheet |

## Tokens

The tokens are shadcn's, with their meaning, so that the registry's components draw in Halogen's colours. Halogen adds the few that those lack, such as `--control`, the edge of an unchecked box, and `--header-height`. A size, a gap, a layer and a duration are Tailwind's own classes.

`tokens.test.ts` checks the values in both themes and densities: 4.5:1 for text, 3:1 for a boundary, a ring and a chart's mark, a visible step between the dark surfaces, and the targets. When it fails, change the token.

A panel's own colours take the same roles. `rust/halogen/src/panel/branding/palette.rs` and `go/internal/palette/palette.go` derive them, with the same rules and the same tests, so change the two with `tokens.css`.

### Colours

`colorClass(color, role)` gives the classes of a schema colour in a role: `text`, `solidText`, `subtle`, `tint`, `surface`, `solid`, `outline`, `pressed`, `checked`, `unchecked`, or a mark's colour as `chart`. The roles read the `--tone-*` variables, which `.color-<name>` binds for a built-in colour, and the panel's nonced style for a registered one. A new coloured part uses a role, never a colour's token by name. `chartColor` gives a series without a colour its place in the palette.

### Density and pointers

`data-halogen-density` sets `--spacing`, which every size and gap of Tailwind's multiplies. A nested region can restate `comfortable`.

- Choose the registry's own size variant, then a class such as `h-8`.
- On a coarse pointer core's `controls.css` grows the controls to 44 pixels in either density.
- `hit-area` grows a small control's target without moving anything: 24 pixels for a mouse, 44 for a finger.
- What must hold a control leaves it room at every height.

### Layers and motion

A pinned part takes `z-10`, a bar over it `z-20`, and the page's own layers more. What opens in the browser's top layer needs none. `--sticky-offset` and `--sticky-offset-bottom` are the heights that sticky bars cover, and the scroll padding follows them. Motion keeps the registry's timing, or takes `duration-100`. Under reduced motion a popup only fades, and a spinner and a skeleton stand still.

### Controls and states

- **A button** is `components/patterns/button.tsx`, which owns its height, fill, text size and pending state. `ActionButton` draws an action with it, and `SubmitButton` a form's. A host gets the registry's own `Button`, in shadcn's variants.
- **A select** is the registry's. `SelectButton` of `components/patterns/select.tsx` is a button that opens a tree or a grid and shows the value.
- **A choice of one view** is `Segmented` with its `Segment`s, of `components/patterns/segmented.tsx`.
- **An icon alone** has a `NameTip` of `components/patterns/tip.tsx`, with its name and its shortcut, and no native `title`. `Tip` is for a text that adds to a name.
- **An edge** says what a control does. `--input` is for one that holds a value, `--control` for a box or a switch that is off, and `--border` for one that acts. A dashed edge is a drop target.
- **The focus** has two signs: the registry's ring on a control, and an outline of 2 px on a link in the text, from `controls.css`. A button's border takes the ring's colour in the dark too, and a toggle, whose plain variant has no border, takes the ring at full strength.
- **A skeleton** holds its room, shows after 200 ms and has no minimum time. `--skeleton-delay` is for one that has waited already.
- **An empty place** is `EmptyState`, with `size="compact"` in a side panel or a widget.

## Stylesheets

- **`app.css`** is the renderer's, and the host's entry, such as `@halogenhq/react/app.css`. It imports UI SDK's layer first, then Tailwind with `source(none)`, core's preset, tokens and controls, and names the renderer's sources. It holds no rule.
- **`controls.css`** of core is what every renderer adds to the registry's controls, by `data-slot`. A rule goes into its `components` layer, where a utility class wins over it: the hit areas, `halogen-input` and the heights of an account page. Outside the layers stands only what must win over the registry's own utilities in a place that a class can't name, with its reason: the 44 pixel targets, a form's read-only field, the View page's contrast, reduced motion and forced colours. A state that is wrong wherever a primitive stands is a class on the primitive, in `components/ui/` of the three renderers.
- **A host's theme** (`Panel::theme`) imports `app.css`, adds its own sources and replaces it in the page, so that one pass orders every utility.
- **A theme preset** (`Panel::theme_preset`) is a crate's or a Go module's sheet of token values and rules on the public hooks, layered over `app.css`. It has no component and no script, and it keeps to the theme contract (D66).
- **The theme contract's version.** A token or a hook that you add joins `theme-contract.json` and its copies, which `theme-contract.test.ts` and each backend's own test hold to core. A rename or a removal starts the next version, which takes the place of the one before it, with Rust's `theme::CONTRACT`, Go's `bundle.ThemeContract` and PHP's `Theme::CONTRACT`. A panel refuses a theme for any other.
- **A plugin's stylesheet** imports `plugin.css`: Halogen's utilities and patterns in the `components` layer, with no reset and no token values. A host's theme wins over it.
- **Fonts** are a stylesheet of their own.

`writing-halogen-rust-packages` has the order in which a page links them.

## Public hooks

A theme, a plugin and the browser suite may select only the attributes in `packages/core/src/css-hooks.ts`: a part, its value and its `data-halogen-state`. Every renderer sets them alike, and `runCorpus` checks each.

- Add hooks in a minor release. Put each name in the theme contract and describe its selector in `docs/customization/design-tokens.md#css-hooks`.
- A rename starts the theme contract's next version. From 1.0 it waits for a major release, after a minor one that sets both names.
- `data-slot` and every other attribute are the renderer's own.

## The panel's policy

Every response has a nonce, and the policy allows no inline script and no unmarked `<style>` (D30, P46).

- Read it with core's `cspNonce`. Inertia, TipTap, CodeMirror and whatever else adds a `<style>` take it. UI SDK reads it by itself.
- Style an element with a class or a variable. A `style` attribute is allowed for a measured value.
- Fonts and images are files.
- `csp.spec.ts` opens each kind of page and fails on a violation.
