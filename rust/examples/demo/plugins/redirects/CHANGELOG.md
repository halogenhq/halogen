# Changelog

All notable changes to `halogen-redirects` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The plugin's words in English and in Vietnamese, in its catalog `RedirectsText`, which the panel that installs it registers: the redirects' labels, Check a link and its answers.
- The Redirects plugin, generic over the application's user (`RedirectsUser`) and its resource of posts (`PostLinks`): the `Redirect` resource and its migration, the Check a link page, the link to Search Console, the banner on a post's edit page, the editors' notice and download of the redirects that lead nowhere, and the listeners that keep a renamed post's old link and forget a deleted post's.
- The `redirects` table on PostgreSQL, MySQL, MariaDB and SQLite, through the application's driver, with exact paths on MySQL and MariaDB.
- The crate's directory as the plugin's `MANIFEST_DIR`, where an application's `assert_plugin_conforms` reads the banner's props schema.
