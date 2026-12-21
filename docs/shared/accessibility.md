---
title: "Accessibility behavior and responsibilities"
description: Renderer guarantees and application responsibilities for keyboard access, labels, focus, announcements, contrast and responsive layouts.
type: explanation
related:
  - extending/custom-components
  - shared/element-contract
  - shared/frontend-conformance
  - shared/design-tokens
---

Halogen targets WCAG 2.2 AA across the panel and its supported interactions. The renderer provides control behavior; your declarations and extensions provide the meaning those controls need.

## Names and relationships

Every input needs a label that identifies its value. Helper text explains format or consequences; an error describes the rejected input. The renderer connects those descriptions to the control and marks invalid state.

Custom fields receive an `id`, `ariaDescribedBy`, `error` and `disabled`. Forward them to the actual control. A custom element uses `controlId` and `describedBy`. Drawing a second label or placing the input behind a shadow root breaks the surrounding field's relationships.

Images need meaningful alternative text or an explicit decorative declaration. Icon-only buttons need operation names. Use status text alongside colors so color isn't the only cue. Server-side declaration checks catch missing labels and image alternatives where possible; application content still needs review.

## Keyboard and focus

The shell exposes **Skip to content**. Dialogs contain focus while open and return it to the trigger when closed. Menus, tabs, selects and reorderable lists provide their documented keyboard interactions. The [shortcut reference](../panels/command-palette.md#keyboard-shortcuts) lists panel-specific keys and their contexts.

After a page visit, route focus moves to useful content. After failed validation, focus reaches the first invalid control. Sticky headers and action bars leave focused controls visible through the shared scroll offsets.

A custom component must preserve focus across value updates. Replacing an entire input node for every keystroke loses caret position and can make the control unusable. Reordering needs keyboard and pointer alternatives, with announcements of the resulting position.

## Announcements and feedback

Loading, result counts, validation failures, selection and reorder outcomes need accessible feedback. Catalog keys carry announcements as well as visible labels. Don't remove them from translations because they aren't visible on screen.

Notifications supplement persistent form errors. A transient toast alone doesn't identify the field to correct. Charts provide a data-table alternative; application charts need equivalent readable values and labels.

## Contrast, motion and scale

The default token checks cover 4.5:1 text contrast and 3:1 control boundaries, focus rings and chart marks on their intended surfaces. Override a token together with its foreground and state roles, then verify light and dark appearance.

Small pointer targets use expanded hit areas. Coarse pointers receive at least 44px controls and hit areas in both densities. Reduced motion removes sliding, scaling and spinning transitions while retaining short fades.

Layouts respond to their container so a form in a dialog can reflow independently of the viewport. Check narrow widths, enlarged text and horizontal overflow; a wide data table can scroll within its region while the page's controls remain reachable.

## Why it works this way

A server schema can require labels and describe intent, but it can't prove the browser's focus order or every extension's DOM. Accessibility belongs to both boundaries. Filament's familiar field and action concepts supply naming; Halogen's renderer contract adds shared browser behavior and executable checks across renderers.

Composing the panel's exported primitives retains tested keyboard and ARIA behavior. Hand-built interactive markup requires you to supply and verify those behaviors yourself. A custom element extends renderer coverage through a property/event contract, but its internal control remains your responsibility.

## Verification responsibilities

`runCorpus` and `runElements` use role, label and text queries and fail on axe violations. The browser suite exercises complete workflows in light and dark at several widths. Automated checks don't establish every WCAG criterion: review keyboard-only operation, screen-reader announcements, content wording and custom visual states manually.

## See also

- How-to: [Build a custom field](../extending/custom-components.md#draw)
- Reference: [Element properties](element-contract.md)
- How-to: [Style a theme](../extending/themes.md#style)
- Testing: [Frontend conformance](frontend-conformance.md)
