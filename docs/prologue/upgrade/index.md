---
title: Upgrade Guide
description: Choose the guides you need, prepare your application and check each step before your users return.
type: how-to
related:
  - prologue/upgrade/0-9
  - prologue/upgrade/0-7
  - prologue/upgrade/0-6
  - prologue/upgrade/0-5
  - prologue/upgrade/0-4
  - prologue/support-policy
  - testing/index
  - production/deployment
---

## Introduction

Before 1.0, a minor release of Halogen may rename or remove public methods. Each minor release has a guide with the code before and after, from the second release in your language on. This page has the steps that are the same for all of them.

:::go
The first release for Laravel Go is 0.5.0. If you [install Halogen](../../getting-started/installation.md) for the first time, you don't need these guides. They are for you if you used a development build, where 0.3 and 0.4 stand for commits and not for releases.

To find out which commit you have, run this command. The commit is at the end of the version:

```shell
go list -m halogenhq.dev/halogen go.laravel.com
```

Compare it with the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).
:::

:::php
The first release for Laravel PHP is 0.7.0. If you [install Halogen](../../getting-started/installation.md) for the first time, you don't need these guides.
:::

## Choosing the guides

Upgrade one minor release at a time, and test your application after each one.

:::php
| You have | Follow |
|---|---|
| 0.8 | [Upgrade to 0.9](0-9.md) |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |

No guide leads to 0.7, because it is the first release. If you used `dev-main` before it, read the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).
:::

:::rust
| You have | Follow |
|---|---|
| 0.8 | [Upgrade to 0.9](0-9.md) |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |
| 0.6 | [Upgrade to 0.7](0-7.md), and then each guide after it |
| 0.5 | [Upgrade to 0.6](0-6.md), and then each guide after it |
| 0.4 | [Upgrade to 0.5](0-5.md), and then each guide after it |
| 0.3 | [Upgrade to 0.4](0-4.md), and then each guide after it |

If you use a commit between two releases, you only need the changes that came after it. For older versions, read the [guides of 0.5.0](https://github.com/halogenhq/halogen/tree/v0.5.0/docs/rust/upgrade) and the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).
:::

:::go
| You have | Follow |
|---|---|
| 0.8 | [Upgrade to 0.9](0-9.md) |
| 0.7 | [Upgrade to 0.8](0-8.md), and then each guide after it |
| 0.6 | [Upgrade to 0.7](0-7.md), and then each guide after it |
| 0.5 | [Upgrade to 0.6](0-6.md), and then each guide after it |
| 0.4 | [Upgrade to 0.5](0-5.md), and then each guide after it |
| 0.3 | [Upgrade to 0.4](0-4.md), and then each guide after it |

If you use a commit between two releases, you only need the changes that came after it. For older versions, read the [guides of 0.5.0](https://github.com/halogenhq/halogen/tree/v0.5.0/docs/rust/upgrade) and the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).
:::

## Preparing the upgrade

Make sure that you can go back before you change anything:

1. Write down the commit that runs in production.
2. Commit your dependency files, such as :rust[`Cargo.toml` and `Cargo.lock`]:go[`go.mod` and `go.sum`]:php[`composer.json` and `composer.lock`].
3. Back up the database.
4. Look in the guide for its migrations, and whether you can undo them. [Going back](../../production/deployment.md#going-back) has the steps.

## Upgrading your application

Do these steps for each guide, on your own machine:

1. Update :rust[`halogen` and the crate of your renderer, such as `halogen-react`, together]:go[the module `halogenhq.dev/halogen`]:php[the package `halogen/halogen`], and update your plugins to releases that support it. :rust[Keep your database driver's Cargo feature enabled.]:go[Keep the drivers in `laravel.Options.Drivers`.]:php[Then run `php artisan vendor:publish --tag=halogen-assets --force`, which copies the panel's files to `public`.]
2. If you use `@halogenhq/core` or the npm package of your renderer, such as `@halogenhq/react`, install the same version. Then update the lock files.
3. Change your code as the guide says. :rust[Fix the errors of the compiler.]:go[Run `go mod tidy`, `go build ./...` and `go vet ./...`, and read what changed in `go.mod` and `go.sum`.]:php[If you use Larastan, run PHPStan and fix its errors.]
4. Build your assets and the application again, and look at the files that a command generated.
5. Run the migrations on a test database, and start the application. Fix the errors that it reports.
6. Run your [tests](../../testing/index.md). The [smoke test](../../testing/index.md#smoke-tests) opens every page of a resource and tries to save as each role. The [schema snapshot](../../testing/resources.md#comparing-what-each-role-sees) shows what an upgrade changed for each role. Then try your actions and your custom components in the browser.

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
