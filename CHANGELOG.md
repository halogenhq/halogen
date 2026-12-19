# Changelog

All notable changes to `halogen-tags` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- In Rust, the Tags pages list the application's own tag model: `TagsPlugin::default().tag_model::<Label>()` over a model that implements `TagsModel` beside laravel-tags' `TagModel`. `TagResource` takes the model after the user, `TagResource<U, T>`.
- `TagsText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<TagsText>(locale, json)`.
- Vietnamese, beside English, in both editions: the plugin's catalog has `lang/vi.json`, key for key of `lang/en.json`.
- A field that writes the tags of one type, with a column and an entry of their names, in both editions. It refuses a tag of another type, and a new tag from a user whom it doesn't let create one, as the user types.
- A filter of the records with any, or every, of the chosen tags of a type, which offers the type's tags as the user types.
- A page of each type's tags, which counts the records that carry each, finds one by its name, renames one in each language, keeps their order over an index of it and deletes one, for the users whom `TagsUser` or `tags.User` lets. It files in the application's sidebar group or cluster.
- Under a tenant, each type is the tenant's own, unless the plugin shares it.
- A deleted owner's tags come off it, for each model that the plugin names.
- A replicated record carries its source's tags, and an import column takes a cell of names.
- Every word from one catalog, `lang/en.json`, the same in both editions, which a Go application translates with `CatalogTranslations`.
