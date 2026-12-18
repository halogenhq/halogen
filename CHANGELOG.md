# Changelog

All notable changes to `halogen-translatable` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- The panel's translation driver over Spatie's laravel-translatable: a save sets each locale that it changes through the model's mutator and Spatie's `TranslationHasBeenSetEvent`, removes a blank one, and keeps a locale that the panel doesn't list. A list, a View page and an export read each value through the model's accessor, with the model's fallback, else the package's, else the application's, and say which locale gave it.
- The plugin brings Spatie's settings, which the environment fills, such as `TRANSLATABLE_FALLBACK_LOCALE`, so the application lists no provider of the package.
- In Rust, `Translatable::model` names each model whose `HasTranslations` columns the panel translates. In Go, a model is translated by the `translatable.Model` methods that it implements.
