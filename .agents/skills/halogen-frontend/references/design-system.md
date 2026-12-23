# Tokens, patterns and themes

Every renderer uses the CSS in `packages/core/css/` (D45). Document token changes in `docs/customization/design-tokens.md` and changes to public selectors under `#css-hooks` on that page.

| File | What it holds |
|---|---|
| `tokens.css` | Every value, as a variable: light under `:root`, dark under `.dark`, the densities, the coarse pointer |
| `preset.css` | Tailwind's theme over the tokens, the breakpoints, the utilities and the patterns' imports |
| `patterns/*.css` | One file per shared composition, as `section.css`, `toolbar.css` or `record-row.css` |
| `contrast.json` | The pairs that must hold a contrast |
| `theme-contract.json` | The tokens and the hooks that each version of the theme contract freezes |
| `fonts.css` | The faces, served from the bundle |
| `plugin.css` | The entry of a plugin's own stylesheet |

## Tokens

A size, a duration, a layer or a colour that a component needs is a token or a utility of the preset. shadcn's names keep their meaning, so that the registry's primitives draw in Halogen's colours unedited.

`tokens.test.ts` checks the values in both themes and densities: 4.5:1 for text, 3:1 for a boundary, a ring and a chart's mark, a visible step between the dark surfaces, the targets and the page's padding. When it fails, change the token.

A panel's own colours take the same roles. `rust/halogen/src/panel/branding/palette.rs` and `go/internal/palette/palette.go` derive them, with the same rules and the same tests, so change the two with `tokens.css`.

### Colours

`colorClass(color, role)` gives the classes of a schema colour in a role: `text`, `solidText`, `subtle`, `tint`, `surface`, `solid`, `outline`, `pressed`, `checked`, `unchecked`, or a mark's colour as `chart`. The roles read the `--tone-*` variables, which `.color-<name>` binds for a built-in colour, and the panel's nonced style for a registered one. A new coloured part uses a role, never a colour's token by name. `chartColor` gives a series without a colour its place in the palette.

### Density and pointers

`data-halogen-density` sets one group of tokens: the controls' three heights, the row's and the navigation item's. A nested region can restate `comfortable`.

- Use `h-control`, `h-control-sm`, `h-row`, `h-nav-item` and their `min-h-` and `size-` forms. Choose the registry's own size variant first.
- A coarse pointer grows them to 44 pixels in either density.
- `hit-area` grows a small control's target without moving anything: 24 pixels for a mouse, 44 for a finger.
- What must hold a control leaves it room at every height.

### Layers and motion

The layers are raised, sticky, shell, overlay and toast. What opens in the browser's top layer needs none. `--sticky-offset` and `--sticky-offset-bottom` are the heights that sticky bars cover, and the scroll padding follows them. Motion uses `--duration-fast` and the easing tokens, and an overlay keeps the registry's timing. Under reduced motion a popup only fades, and a spinner and a skeleton stand still.

### Controls and states

- **A button** is `components/patterns/button.tsx`, which owns its height, fill, text size and pending state. `ActionButton` draws an action with it, and `SubmitButton` a form's. A host gets the registry's own `Button`, in shadcn's variants.
- **A select's trigger** and its popup are `components/patterns/select.tsx`, as is `SelectButton`, for a button that opens a tree or a grid and shows the value.
- **A choice of one view** is `Segmented` with its `Segment`s, of `components/patterns/segmented.tsx`.
- **An icon alone** has a `NameTip` of `components/patterns/tip.tsx`, with its name and its shortcut, and no native `title`. `Tip` is for a text that adds to a name.
- **An edge** says what a control does. `--input` is for one that holds a value, and `--border` for one that acts and for a field that the user can't change (`fields/control-state.ts`). A dashed edge is a drop target.
- **The focus** has two signs: the registry's ring on a control, and an outline of 2 px on a link in the text, from `app.css`.
- **A skeleton** holds its room, shows after 200 ms and has no minimum time. `--skeleton-delay` is for one that has waited already.
- **An empty place** is `EmptyState`, with `size="compact"` in a side panel or a widget.

## Stylesheets

- **`app.css`** is the renderer's, and the host's entry as `@halogenhq/react/app.css`. It imports UI SDK's layer first, then Tailwind with `source(none)`, the preset and the tokens, and names the renderer's sources.
- **A host's theme** (`Panel::theme`) imports `app.css`, adds its own sources and replaces it in the page, so that one pass orders every utility.
- **A theme preset** (`Panel::theme_preset`) is a crate's or a Go module's sheet of token values and rules on the public hooks, layered over `app.css`. It has no component and no script, and it keeps to the theme contract (D66).
- **The theme contract's version.** A token or a hook that you add joins `theme-contract.json` and its copy in `rust/halogen/resources/`, which `theme-contract.test.ts` and the crate's own test hold to core. A rename or a removal starts the next version, with Rust's `theme::CONTRACT` and Go's `bundle.ThemeContract`.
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
