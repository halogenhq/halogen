# Changelog

All notable changes to `redirects` are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the plugin follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The plugin's words in English and in Vietnamese, in its catalog `Text`, which the panel that installs it registers: the redirects' labels, Check a link and its answers.
- The Redirects plugin, generic over the application's user (`User`) and given the application's posts (`PostLinks`): the `Redirect` resource and its migration, the Check a link page, the link to Search Console, the banner on a post's edit page, the editors' notice and download of the redirects that lead nowhere, and the listeners that keep a renamed post's old link and refuse a title that another post's old link holds.
- The `redirects` table on PostgreSQL, MySQL, MariaDB and SQLite, through the application's driver, with exact paths on MySQL and MariaDB.
- The Rust crate's bundle and props' schemas, embedded, so an application installs the plugin with no Node.
