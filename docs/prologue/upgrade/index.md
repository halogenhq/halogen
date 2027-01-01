---
title: Upgrade Guide
description: Choose the guides you need, prepare your application and check each step before your users return.
---

## Introduction

Before 1.0, a minor release of Halogen may rename or remove public methods. Each minor release has a guide with the code before and after, from the second release in your language on. This page has the steps that are the same for all of them.

:::go
The first release for Laravel Go is 0.5.0. If you [install Halogen](../../getting-started/installation.md) for the first time, you don't need these guides.
:::

:::php
The first release for Laravel PHP is 0.7.0. If you [install Halogen](../../getting-started/installation.md) for the first time, you don't need these guides.
:::

## Choosing the guides

Upgrade one minor release at a time, and test your application after each one.

:::php
| You have | Follow |
|---|---|
| 0.10 | [Upgrade to 0.11](0-11.md) |
| 0.9 | [Upgrade to 0.10](0-10.md), and then each guide after it |
| 0.8 | [Upgrade to 0.9](0-9.md), and then each guide after it |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |

No guide leads to 0.7, because it is the first release. If you used `dev-main` before it, read the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).
:::

:::rust
| You have | Follow |
|---|---|
| 0.10 | [Upgrade to 0.11](0-11.md) |
| 0.9 | [Upgrade to 0.10](0-10.md), and then each guide after it |
| 0.8 | [Upgrade to 0.9](0-9.md), and then each guide after it |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |
| 0.6 | [Upgrade to 0.7](0-7.md), and then each guide after it |
| 0.3 to 0.5 | The [guides in the docs of 0.8.0](https://github.com/halogenhq/halogen/tree/v0.8.0/docs/prologue/upgrade), up to 0.6, and then each guide here |

If you use a commit between two releases, you only need the changes that came after it. For older versions, read the [guides of 0.5.0](https://github.com/halogenhq/halogen/tree/v0.5.0/docs/rust/upgrade).
:::

:::go
| You have | Follow |
|---|---|
| 0.10 | [Upgrade to 0.11](0-11.md) |
| 0.9 | [Upgrade to 0.10](0-10.md), and then each guide after it |
| 0.8 | [Upgrade to 0.9](0-9.md), and then each guide after it |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |
| 0.6 | [Upgrade to 0.7](0-7.md), and then each guide after it |
| 0.5 | The [guides in the docs of 0.8.0](https://github.com/halogenhq/halogen/tree/v0.8.0/docs/prologue/upgrade), up to 0.6, and then each guide here |

If you use a commit between two releases, you only need the changes that came after it.
:::

## Preparing the upgrade

Make sure that you can go back before you change anything:

1. Write down the commit that runs in production.
2. Commit your dependency files, such as :rust[`Cargo.toml` and `Cargo.lock`]:go[`go.mod` and `go.sum`]:php[`composer.json` and `composer.lock`].
3. Back up the database.
4. Look in the guide for its migrations, and whether you can undo them. [Going back](../../production/deployment.md#going-back) has the steps.

## Upgrading your application

Do these steps for each guide, on your own machine. Halogen also has a [skill](../../getting-started/ai-coding-agents.md#upgrading-with-your-agent) that lets your coding agent do them.

1. Update :rust[`halogen` and the crate of your renderer, such as `halogen-react`, together]:go[the module `halogenhq.dev/halogen`]:php[the package `halogen/halogen`], and update your plugins to releases that support it. :rust[Keep your database driver's Cargo feature enabled.]:go[Keep the drivers in `laravel.Options.Drivers`.]:php[Then run `php artisan vendor:publish --tag=halogen-assets --force`, which copies the panel's files to `public`.]
2. If you use `@halogenhq/core` or the npm package of your renderer, such as `@halogenhq/react`, install the same version. Then update the lock files.
3. Change your code as the guide says. :rust[Fix the errors of the compiler.]:go[Run `go mod tidy`, `go build ./...` and `go vet ./...`, and read what changed in `go.mod` and `go.sum`.]:php[If you use Larastan, run PHPStan and fix its errors.]
4. Look for the old code that still :rust[compiles]:go[compiles]:php[runs] but does something else. The guide has a line that starts with **Search for** under each change of this kind. Search your whole project for what it names, and read each place.
5. Build your assets and the application again, and look at the files that a command generated.
6. Run the migrations on a test database, and start the application. Fix the errors that it reports.
7. Run your [tests](../../testing/index.md). The [smoke test](../../testing/index.md#smoke-tests) opens every page of a resource and tries to save as each role. The [schema snapshot](../../testing/resources.md#comparing-what-each-role-sees) shows what an upgrade changed for each role. Then try your actions and your custom components in the browser.

## Deploying the upgrade

An upgrade may change the database and the queued jobs, so deploy it in this order:

1. If the guide says that old jobs can't run on the next version, let the old workers finish them.
2. Stop the traffic to the application.
3. Deploy the build with the same application key. With another key, encrypted data can't be read.
4. Run the migrations once.
5. Run :rust[`laravel halogen:doctor --strict`]:go[`laravel halogen:doctor --strict`]:php[`php artisan halogen:doctor --strict`] with the settings of production, and fix what it reports.
6. Allow the traffic again, and restart the workers.
7. Check one queued action and one file download.

[Deployment](../../production/deployment.md) describes a normal deployment, and [Health Checks](../../production/health-checks.md) explains the messages of the command.
