# Core and the renderer

What each kind of component needs in the three renderers.

Put decoding, conditions, query encoding, request construction and shared presentation rules in core with their tests. Keep layout and controls in the renderers. A feature is drawn by React, Vue and Svelte in the same change.

Start in `packages/react/src/components/` and follow the dispatch for a sibling of the same kind. The table names React's files. Vue and Svelte have each at the same path in their own extension, or as a folder of that name when React's file holds several components. `halogen-frontend` lists [how the three differ](../../halogen-frontend/SKILL.md#the-renderers).

| Kind              | Implementation and dispatch                                                                                                                          |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| Field             | Export a component such as `TextareaField` over `FieldProps<Textarea>` from `fields/textarea.tsx`. Wire it into `Control` in `form/form-field.tsx`.  |
| View value        | Check core's `isPresented`. Update `entries/field-value.tsx` when View draws a value. A field with affix actions keeps its control.                  |
| Layout or content | Implement the drawing in `layouts/` or beside similar fields and register in `Layout` or `Content` in `form/form-renderer.tsx`.                      |
| Entry             | Use `entries/<name>-entry.tsx` and `EntryContent` in `entries/entry.tsx`. Share the value drawing with its column.                                   |
| Column            | Use `columns/<name>-column.tsx` and `columns/column-cell.tsx`. Editable columns also need `columns/editable-cell.tsx` and core's `isEditableColumn`. |
| Filter            | Add the control under `filters/` and dispatch from `filterControl` in `filters/table-filters.tsx`.                                                   |
| Widget            | Register in `Content` in `widgets/widget.tsx`. Check dashboard, resource page and assistant screen data.                                             |
| Action            | Follow the trigger and modal in `actions/`. Built-in labels and icons belong in `actions/builtin-actions.tsx`.                                       |

Keep a field controlled. Use the supplied ID, description, error, disabled state and `onChange`. Add it to `showsReadOnly` if it draws its own read-only state. Let the field wrapper draw suggestions. A layout hides when all its children are hidden, applies core's `placement` and manages focus when opening. End an exhaustive schema switch with `unreachable` so a missing variant fails type checking.

Check narrow cards as well as full tables. Assign `card_title`, `card_description`, `card_badge`, `card_meta` and an image's `card_image` where needed. In `table/cards.rs`, `default_places` runs only when no column has an explicit role. Once you place one column, place every column needed on the card. Editable cells use `cellWrite`, handle their own clicks and show just the value when editing is denied.

## Chunks and placeholders

Text inputs, checkboxes, toggles and light layouts load with the form. For other controls add a dynamic import to `chunks` in `form/form-chunks.ts` under the schema name. Use `lazyExport(chunks.Textarea, 'TextareaField')` as a pattern in React, and `lazyPart` in Vue and Svelte. A static import on the eager path defeats the split.

Reserve the control's space with `FieldPlaceholder` or `LayoutPlaceholder`. A placeholder accepts no input. Extend `preload` for any nested components beyond `children` and a builder's `blocks`. Verify that a nested control can start loading alongside its layout. Compare the size of the pages that load it, as `halogen-frontend` says for the bundle.

## Interactive controls and the agent bridge

Use UI SDK directly or through the shadcn registry. When a control needs custom behavior, compose SDK primitives in core and draw the parts with `createParts` in each renderer. Follow the [UI SDK guide](../../halogen-frontend/references/ui-sdk.md), [forms](../../halogen-frontend/references/forms.md), [lists](../../halogen-frontend/references/lists.md) and [design system](../../halogen-frontend/references/design-system.md). Test the accessible name, keyboard operation, focus return and submitted value.

Keep the agent bridge and WebMCP off (D54). Core primitives declare `agent: { actions: [] }`. Components pass no `agent` prop. The bundle check rejects `data-agent-` attributes. Expose assistant operations through server tools and their authorization checks.
