# Words and icons

This names React's files. Vue and Svelte have them at the same path, as [the renderers](../SKILL.md#the-renderers) says.

Core and every official plugin maintain two complete locales, English (`en`) and Vietnamese (`vi`) (D82). Supply both translations when you change a message, including accessible names and announcements. Keep the placeholders. Vietnamese counts use `.other`.

- **Declare** core keys in `packages/core/lang/en.json`, the source of `MessageKey` and the fallback text. Hosts add other languages with `translations`, or with Laravel's `lang` files. The server resolves host labels before it sends them.
- **Isolate** a value whose direction isn't the panel's: `<bdi>` around a record's text, a name or an affix, and `dir="ltr"` on a code, a time or a counter.
- **Load** the ES module at `panel.catalogUrl`. It includes the host's overrides. Core caches the module by its hashed URL. In `resolve`, await `loadCatalog(url)` alongside the page so a language change takes effect before the render.
- **Read** messages through `useTranslator()` in a component and `translator(props)` in a layout. Replace UI SDK and registry defaults at the call site. The lint rule `i18next/no-literal-string` catches literal text.
- **Test** with `registerCatalog(url, messages)`, using `english` or `catalogOf(overrides)` from `src/test/catalog.ts` and core's `wordsOf(locale, messages)`. Backend tests check the keys they read. Each Forge checks Vietnamese coverage against core's English keys. The boot check covers every locale a registered plugin catalog supplies (#821).

- **Icons** are Lucide names, in `contract/v1/icons.schema.json` with the release that they come from. The contract's test compares them with the root's pinned `lucide-static`, and `lucide-react`, `@lucide/vue` and `@lucide/svelte` are of the same release.
- **An icon's drawing comes with its name**, in the `iconNodes` or `recordIconNodes` beside it, and core's `icon-nodes.ts` keeps it by name for the session. `keepPageIconNodes(props)` reads a page's in `resolve`, and `keepIconNodes(value)` a flash's, a broadcast's and, through `requestJson`, a JSON answer's. A new prop that loads by itself and names icons needs its own map in the contract.
- `Icon` draws a kept drawing, and a host's `custom:` one, with the `<Icon>` of Lucide's package for the framework. A name without a drawing keeps its place empty, and `reportUndrawnIcon` reports it once, unless the caller gives a `missing`. On a built-in page, that report means that a prop lacks its drawings. A host's component imports its icons from Lucide's package. `AliasedIcon` lets the panel replace a built-in's.
