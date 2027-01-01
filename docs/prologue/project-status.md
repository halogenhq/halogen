---
title: Project Status
description: Find out who maintains Halogen, how changes are checked, what the security reviews found and what to expect before 1.0.
---

## Introduction

Before your team builds on Halogen, find out here who maintains it and how it is checked. Each answer links to where you can check it yourself.

## Who maintains it

Halogen has one maintainer, who decides what goes in and approves each release. There is no company behind it. The [list of contributors](https://github.com/halogenhq/halogen/graphs/contributors) shows who has committed.

AI agents write much of the code, the tests and this documentation. The maintainer directs them. The [instructions they follow](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and the [reasons for each decision](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md) are in the repository.

## How a change is checked

Changes land through pull requests, which anyone can read. Each one runs the lints and tests of the areas it touches:

- Every language answers the same HTTP requests in the tests, and their builders are compared with the same [stored output](https://github.com/halogenhq/halogen/tree/main/conformance).
- The code samples on these pages come from an [example store](../getting-started/index.md#example-apps) in each language, which is built and tested too.
- The browser suite, with its accessibility checks, runs on a pull request that changes what a browser shows. Each night it runs for every language too, and before a release for every language with every renderer.

Most pull requests merge once their checks pass. The maintainer may also merge sooner, and does so at times. The checks then run on the merged code.

No second person has to approve a change. If your rules ask for that, Halogen doesn't meet them. You may read the [merged pull requests](https://github.com/halogenhq/halogen/pulls?q=is%3Apr+is%3Amerged) to judge for yourself.

Each night, a longer run adds the oldest supported version of each database, the browser suite in Chromium, and a first installation in a fresh application. WebKit, the engine of Safari, and Firefox run beside them and hold back no release. A release runs all of it again on its own commit, with the newest version of each database. The [release workflow](https://github.com/halogenhq/halogen/blob/main/.github/workflows/release.yml) looks for that run to be green, and waits for the maintainer's approval. The maintainer can release without it, and did so for 0.7.0.

## What the security reviews found

The project reviews its own security, and the [notes of its first reviews](https://github.com/halogenhq/halogen/blob/v0.10.1/roadmap/phases/p36-release-hardening.md) are public. The repository has no report from an outside auditor.

There are 24 [published advisories](https://github.com/halogenhq/halogen/security/advisories), 17 rated moderate and seven low. They concern the released packages of Rust and Go, and the last one in the table concerns PHP too. Those fixed before 0.6.0 concern Rust alone:

| What went wrong | Advisories | Fixed in |
|---|---|---|
| Users who may open a record could read values that the application hides from them | [GHSA-96w2-q767-c8qm](https://github.com/halogenhq/halogen/security/advisories/GHSA-96w2-q767-c8qm), [GHSA-x2j2-5hpq-p2w2](https://github.com/halogenhq/halogen/security/advisories/GHSA-x2j2-5hpq-p2w2) | 0.4.1, 0.5.0 |
| A table over a custom source showed HTML that wasn't cleaned | [GHSA-cwc6-8xxg-x63c](https://github.com/halogenhq/halogen/security/advisories/GHSA-cwc6-8xxg-x63c) | 0.4.1 |
| Access tokens, OAuth clients and AI clients reached or learned more than they should | [GHSA-2mph-pvpr-vgxg](https://github.com/halogenhq/halogen/security/advisories/GHSA-2mph-pvpr-vgxg), [GHSA-c7qq-r7rq-f34x](https://github.com/halogenhq/halogen/security/advisories/GHSA-c7qq-r7rq-f34x), [GHSA-6mp2-65vx-9f9r](https://github.com/halogenhq/halogen/security/advisories/GHSA-6mp2-65vx-9f9r) | 0.5.0 |
| Anyone could make the server fetch a public HTTPS address | [GHSA-r88r-523q-6pjm](https://github.com/halogenhq/halogen/security/advisories/GHSA-r88r-523q-6pjm) | 0.5.0 |
| Rate limits could be avoided over IPv6 | [GHSA-v92p-8rq4-jjxv](https://github.com/halogenhq/halogen/security/advisories/GHSA-v92p-8rq4-jjxv) | 0.5.0 |
| Users could copy a record that the policy refuses to show them | [GHSA-2h6g-86f2-mvqq](https://github.com/halogenhq/halogen/security/advisories/GHSA-2h6g-86f2-mvqq) | 0.6.0 |
| Users could attach or detach a record whose form was locked | [GHSA-5xp5-6wqp-qhj9](https://github.com/halogenhq/halogen/security/advisories/GHSA-5xp5-6wqp-qhj9) | 0.6.0 |
| A table cell in Rust linked to any URL that its record held | [GHSA-f5h6-3fr8-g8p8](https://github.com/halogenhq/halogen/security/advisories/GHSA-f5h6-3fr8-g8p8) | 0.6.0 |
| An editor could stop the Go process with a very deep shared draft | [GHSA-9cxj-77jf-fw9v](https://github.com/halogenhq/halogen/security/advisories/GHSA-9cxj-77jf-fw9v) | 0.6.0 |
| The activity log and a write's events told passwords in a repeater's items | [GHSA-838m-9qhx-33vh](https://github.com/halogenhq/halogen/security/advisories/GHSA-838m-9qhx-33vh) | 0.6.1 |
| The Activity page showed entries of records and users that the reader may not see | [GHSA-884p-8f4x-922m](https://github.com/halogenhq/halogen/security/advisories/GHSA-884p-8f4x-922m) | 0.6.1 |
| A panel accepted an identity provider's grant for another host of the application | [GHSA-9p5c-wc5j-w8mm](https://github.com/halogenhq/halogen/security/advisories/GHSA-9p5c-wc5j-w8mm) | 0.6.1 |
| Connected apps kept scopes, or were shared between panels, against what the user allowed | [GHSA-h4g7-4p2h-j3j5](https://github.com/halogenhq/halogen/security/advisories/GHSA-h4g7-4p2h-j3j5) | 0.6.1 |
| Private images and the outcome of a bulk action reached users who may list a record but not view it | [GHSA-m8ph-7qf4-84qh](https://github.com/halogenhq/halogen/security/advisories/GHSA-m8ph-7qf4-84qh), [GHSA-c457-h3cw-pmm5](https://github.com/halogenhq/halogen/security/advisories/GHSA-c457-h3cw-pmm5) | 0.6.1 |
| Users who may open a record could read the passwords in a repeater's items | [GHSA-4rw4-9xmj-84px](https://github.com/halogenhq/halogen/security/advisories/GHSA-4rw4-9xmj-84px) | 0.6.2 |
| A list's filter offered and applied a field that is hidden from the user | [GHSA-66w3-x95x-5mmm](https://github.com/halogenhq/halogen/security/advisories/GHSA-66w3-x95x-5mmm) | 0.6.2 |
| A list that several tenants share showed related records of other tenants | [GHSA-496x-c8v9-pg96](https://github.com/halogenhq/halogen/security/advisories/GHSA-496x-c8v9-pg96) | 0.9.0 |
| The dialog of an action took any password where it asked for the user's own | [GHSA-rrmr-fjhx-c9jq](https://github.com/halogenhq/halogen/security/advisories/GHSA-rrmr-fjhx-c9jq) | 0.9.0 |
| A copy of a record kept the passwords in a repeater's items | [GHSA-2crc-4m65-88x9](https://github.com/halogenhq/halogen/security/advisories/GHSA-2crc-4m65-88x9) | 0.9.0 |
| Some texts of a record showed HTML that wasn't cleaned | [GHSA-6q8m-h592-r27r](https://github.com/halogenhq/halogen/security/advisories/GHSA-6q8m-h592-r27r) | 0.9.1 |

Not every security fix has an advisory. The [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) lists them all, under **Security** for each release.

If you find a hole, [report it privately](support-policy.md#security-policy). You get an answer within 7 days. There is no promised date for a fix. The [support policy](support-policy.md) says which versions receive fixes.

## If the maintainer stops

No successor is named. This is what you would still have:

- **The code.** Halogen has the [MIT license](https://github.com/halogenhq/halogen/blob/main/LICENSE.md), so you may fix it, change it and publish your own version. The tests, these pages and the release workflow are in the same repository.
- **The running panel.** It is part of your application, which also serves its frontend. No page of the panel calls a server of ours, and there is no license key to check.
- **Your data.** It stays in your own database, in your own tables.

You wouldn't receive fixes any more, or a version for the next release of Laravel. Each minor release of Halogen [runs on one of Laravel](support-policy.md#laravel-versions), so you would have to do that work yourself.

A few features do reach other servers, and only if you use them. The [assistant](../ai-and-api/assistant.md) calls the AI provider you choose.:rust[ The `halogen:doctor` command downloads a list of plugin problems from GitHub when you [ask for it](../production/health-checks.md#running-the-checks-in-a-release).]:go[ The `halogen:doctor` command downloads a list of plugin problems from GitHub when you [ask for it](../production/health-checks.md#running-the-checks-in-a-release).]

## Before version 1.0

Halogen follows the rules of the [support policy](support-policy.md#what-a-release-may-change). Know these things before you choose it:

- **Breaking changes.** Until 1.0, a minor release may break your code. Its [upgrade guide](upgrade/index.md) tells you what to change.
- **Few users.** Halogen's first release came out in December 2026, and few teams outside the project are known to use it. You may be the first to meet a problem.
- **Nightly checks.** Each night, most of the checks of a release run on the development branch, and some nights fail. Look at the [latest results](https://github.com/halogenhq/halogen/actions/workflows/nightly.yml).
:::rust
- **The time of an edit.** When you change a resource, `laravel dev` compiles your application again, restarts it and refreshes the browser. In the application of the [quickstart](../getting-started/quickstart.md), with Halogen 0.10.1 on a GitHub runner with 4 cores of an AMD EPYC 9V45 and 15 GB of memory, the browser showed the change 5.8 seconds after the save, 7.3 seconds with 10 resources and 10.9 seconds with 30.
:::

:::go
- **The time of an edit.** When you change a resource, `laravel dev` compiles your application again, restarts it and refreshes the browser. In the application of the [quickstart](../getting-started/quickstart.md), with Halogen 0.10.1 on a GitHub runner with 4 cores of an AMD EPYC 7763 and 15 GB of memory, the browser showed the change 12 seconds after the save, 15 seconds with 10 resources and 23 seconds with 30.
:::

:::php
- **The time of an edit.** PHP reads your code on each request, so a change to a resource shows when you reload the page. In the application of the [quickstart](../getting-started/quickstart.md), with Halogen 0.10.1 on a GitHub runner with 4 cores of an AMD EPYC 7763 and 15 GB of memory, it reloaded by itself half a second after the save, also with 30 resources, once Vite watched the `app` folder.
:::

The [roadmap](https://github.com/halogenhq/halogen/blob/main/roadmap/README.md) shows what comes next, and what has to happen before 1.0.
