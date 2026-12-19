# Changelog

All notable changes to `halogen-health` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and every package of the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) at one version.

## [Unreleased]

### Added

- `HealthText`, the plugin's catalog, is public, so an application rewords its messages or gives it another locale with the panel's `catalog_translations::<HealthText>(locale, json)`.
- The plugin's checks go by the same names in both editions, which the panel lists among its abilities and its grant hooks answer: `HealthPolicy::view` for the Health page and the home dashboard's card, and `RunHealthChecks::authorize` for **Run checks**.
- Vietnamese, beside English, in both editions: the plugin's catalog has `lang/vi.json`, key for key of `lang/en.json`.
- The catalog names the checks that laravel-health builds in, and the table of runs has a heading, both in the request's locale. A check that the application names or labels keeps its label.
- A Health page with a card for each of the application's checks, which shows what the check measured or else its status in words, as Healthy, the runs before the last one and an action that runs the checks, five times a minute at most for each user.
- The number of checks that need attention, in the sidebar and on the home dashboard.
- Running the checks works on a panel with `database_transactions` too: they run once the action's transaction commits. A run that fails is reported, and its toast says so.
- The plugin's texts in an English catalog.
- `CheckUser`, whom the plugin directory's check signs in.

### Fixed

- A check's card words what laravel-health's own checks find, and a check that didn't finish, in the request's locale, with the numbers that the check measured. It showed laravel-health's English.
- A run's status in the runs' table reads in the request's locale, as the rest of the page does. It read in English, the catalog's words at boot.
- In Rust, laravel-health's service provider registers beside another Spatie package, whether the application or another plugin brings it.
