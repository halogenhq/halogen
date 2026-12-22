# Laravel's localization and Halogen's catalogs, 2026-12-22

Both frameworks merged localization with JSON translations on 2026-12-21: [laravel/rust-framework#309](https://github.com/laravel/rust-framework/pull/309) at `2be0dee05` and [laravel/go-framework#780](https://github.com/laravel/go-framework/pull/780) at `545ebb31e`. Go's #640, by another author, was closed for it. Neither is in Laravel 0.4, so this concerns the Halogen minor that requires Laravel 0.5.

The rule (D36, D75): Halogen drops what Laravel gives and keeps what Laravel lacks. This compares the two and gives P35 its tasks, T35.12 to T35.15. Nothing is built yet.

## Sources

- The guides: `docs/localization.md` of each framework, on `0.x`.
- Rust: `crates/core/src/lang/{mod,plural}.rs`, `crates/http/src/validation/messages.rs`, `crates/queue/src/queue/payload.rs`, `src/lang/commands.rs`.
- Go: `lang/lang.go`, `lang_publish.go`, `internal/translations/{files,replace,translations}.go`, `validation/messages.go`, `mail/mail.go`, `notification/{notification,queue}.go`, `queue/payload.go`, `web/request.go`.
- Halogen: `rust/halogen/src/i18n/**`, `rust/halogen/src/panel/locale.rs`, `go/i18n/**`, `go/internal/{localize,messages}/**`, `go/locale.go`, `go/origin.go`, `packages/core/lang/{en,vi}.json`, `docs/panels/languages.md`.

## Side by side

| | Laravel, the same in both languages | Halogen |
|---|---|---|
| Files | `lang/<locale>.json`, one for the application | One flat JSON for each locale of each catalog, passed in code |
| Key | The English text | A dotted key, such as `resources.created`; a typed one for a host's catalog |
| Lookup | `lang::get!(text, name = v)`; `lang.Get(ctx, text, "name", v)` | By key, in the panel's catalog or a host's |
| Replacement | `:name`, `:Name`, `:NAME` in one pass | The same |
| Plurals | `lang::choice!`, `lang.Choice`: an object under the English plural, with CLDR's categories and exact numbers such as `=0` | `key.one`, `key.other`: CLDR's categories, no exact number, by the same rules in the browser |
| Request's locale | `set_locale` in Rust, `lang.WithLocale` in Go; `APP_LOCALE` until then | `Panel::locale`, `locale_with`, the user menu's choice; kept in Halogen's own hidden context |
| `Accept-Language` | `request.preferred_locale()`, among `APP_LOCALE` and the application's files | None: the host's resolver reads the header |
| Fallback | The locale, without its region, `APP_FALLBACK_LOCALE`, the English text | The locale, without its region, else the panel's default; a message that it lacks shows `en`'s |
| A missing translation | Shows English | Shows English, and the boot refuses an unknown key, a panel locale without messages and an incomplete host catalog |
| Validation | A message and a field's label are translated by their English text | `validation.*` by key; a column's name under `validation.attributes.<column>` |
| Publishing | `lang:publish <locale>` adds the framework's messages, untranslated, and keeps what is there | None: the host copies keys from `docs/shared/catalog.md` |
| Packages | `app.translations(embed!("lang"))`, `Registrar.Translations(fs.FS)`; the application's files win | A plugin's typed catalog; `catalog_translations` rewords it for one panel |
| Mail and notifications | `locale("es")`, or the recipient's (`Address::with_locale` and `preferred_locale` in Rust, `PreferredLocale()` in Go) | `Panel::preferred_locale_with` for the panel's bell and mentions |
| Queue | A job keeps the locale that was set when it was dispatched | A job keeps Halogen's hidden locale, zone and formatting locale |
| Browser | Nothing: translations are read on the server alone | The merged catalog as one module at `{panel}/lang/{locale}.js` |

## Findings

1. **A panel's request has two locales.** Halogen keeps its own and never sets the framework's. In a Vietnamese panel, `lang::get!` in a host's hook, a mail that an action queues, a page's framework error and a job that an action dispatches all read `APP_LOCALE`. This is a defect as soon as Halogen runs on Laravel 0.5, whatever else is decided.
2. **English text can't be the key of Halogen's own messages.** 14 English texts of the catalog have two Vietnamese translations, by where they show: "View" is "Xem" and "Hiển thị", "On" is "Trên" and "Bật", "Write" is "Viết" and "Ghi". Laravel's files hold one.
3. **The browser needs the whole catalog.** The renderer looks its messages up by key, with types generated from `en.json`, and picks plurals with `Intl.PluralRules`. Neither framework lists a locale's translations or tells which locales it has, so nothing could build that module from its files.
4. **Validation is written twice.** 68 of the 92 texts under `validation.*` equal the framework's templates to the letter. A host that filled in `lang/es.json` after `lang:publish` translates them again for the panel.
5. **An already translated text passes through unharmed.** Laravel finds no entry for a Vietnamese sentence and shows it as it is, so Halogen's localized failures can go on through the framework's validator.
6. **The host's words have two homes.** An application on Laravel 0.5 has `lang/vi.json` for its pages and mails, and needs a typed `Catalog` with files of its own for the same words in the panel. A plugin has the same choice.
7. **The tags differ in spelling.** Laravel compares `pt-br` and `pt_BR` as one and names its files `pt_BR.json`; Halogen takes BCP 47 tags, which `Intl` requires.
8. **Reaching it needs no internals.** Rust's `lang::get!` and `lang::choice!` take any expression, and `set_locale` and `locale` are public. The rest of the module is `#[doc(hidden)]`. In Go, `lang.Get`, `Choice`, `Locale` and `WithLocale` are public, and a miss shows only as the text itself, in both.

## What stays Halogen's

- **The keyed catalog of its own messages,** English and Vietnamese (D17, D82), with the overrides of `Panel::translations`: findings 2 and 3.
- **The catalog's module for the browser,** its hash and the plural rules there.
- **The panel's choice of a locale:** its default, the list that it offers, the user menu's switcher and the resolver for each user. Laravel has one locale for the application and leaves the choice to a middleware.
- **The formatting locale, the time zone and the writing direction.** Laravel has none of them.
- **The boot's checks** of keys, plural forms and locales.
- **The content's locales** (P66 Translatable), which are data.

## What goes

- The hidden context value for the locale, and the code that carries it through jobs: Laravel's locale does both.
- The host's own copy of the framework's validation messages.
- The typed catalogs of hosts and plugins, if the maintainer agrees.

## The maintainer's choice: a host's own labels

| | Laravel's files alone | The typed catalog alone, as today | Both |
|---|---|---|---|
| A label | `label("Starts at")`, translated by `lang/vi.json` | `label(Forge::StartsAt)` | Either |
| For | One place for an application's words, the framework's way, with nothing to learn or register. Plugins ship `lang/` as any package | A misspelt key doesn't compile, a missing translation stops the boot, and two uses of one English word may differ | Nobody rewrites anything |
| Against | A missing translation shows English, and one English text has one translation. Hosts and ten plugins move | An application keeps two systems, against D36 and D75 | Two ways to do one thing, for good |

**Recommendation: Laravel's files alone.** Words given to a builder are translated where they show, `Catalog` and `catalog_translations` go in the same minor, and `halogen:doctor` lists the labels that a panel's locale leaves in English, which replaces the boot's check without stopping a boot. A word with two meanings takes two English texts. T35.12 and T35.13 are the same under any answer.

## Order

T35.12, then T35.13, then T35.14 after the choice, then T35.15. All of them belong to the minor on Laravel 0.5 (0.6.0), in both languages at once.
