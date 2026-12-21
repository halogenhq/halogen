---
title: Test in a browser
description: Run a shipping scenario and an accessibility check in Chromium against a seeded Go application on a private port.
type: how-to
related:
  - testing/index
  - testing/forms
  - shared/write-a-renderer
  - shared/renderer-contract
prerequisites:
  - testing
---

Test that a staff member can ship an order, see the confirmation and find the order in **Shipped**. Use [HTTP tests](index.md) for the policy decisions and database changes behind that interaction.

## Choose what needs a browser

Pick a task where the sequence matters. After a shipment succeeds, the row should disappear from **Pending**. If the server refuses a shipment, the order should stay in the queue and the user should see the reason. Try the same task with the keyboard and check where focus lands.

## Add a Playwright workspace

Add an `e2e` directory to your application. Install `@playwright/test` and `@axe-core/playwright` as development dependencies in your application's npm workspace. Commit the lock file and install Chromium with `npx playwright install chromium`.

Copy Shop's [Playwright configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/testing/browser-tests/e2e/playwright.config.ts) and [order tests](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/testing/browser-tests/e2e/orders.spec.ts) into `e2e`. Run the commands below from the application root, the directory containing `go.mod`.

## Serve the panel on a private port

Build the Go binary with `go build -o shop-e2e .`. Give the test application its own `APP_KEY`. Set `E2E_PORT` to a free port from 8001 through 65535 and `E2E_DATABASE_URL` to a disposable database. Use a database that survives between processes, since the migration and server run separately.

:::warning
`migrate:fresh` drops every table on its connection. Check the database name before each run. Give each parallel job a separate database and port.
:::

Seed the database with `DATABASE_URL="${E2E_DATABASE_URL:?}" ./shop-e2e migrate:fresh --seed --force`. Run `npx playwright test --config e2e/playwright.config.ts`.

[Playwright's web server](https://playwright.dev/docs/test-webserver) starts the binary on the loopback address and waits for `/admin/login`. The configuration passes the same database to the server, runs queued work synchronously and uses one worker so tests share the seed in order. Playwright stops the server after the suite. Drop the run's database when you're finished.

## Find elements as a user does

The [shipping test](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/testing/browser-tests/e2e/orders.spec.ts) signs in with the seeded staff account. It finds the row containing **#10320** and presses **Mark as shipped** inside that row. Scope the confirmation to the **Notifications** region. The live region also announces the message, so looking for its text across the page finds two matches.

Wait for the row to leave **Pending**, then open **Shipped** with the same number in the search. Checking the status in that row distinguishes a successful shipment from a row that vanished after a reload.

Prefer role, accessible name, label and visible text in locators. Reserve `data-halogen` selectors for tests of the [public hooks](../../shared/design-tokens.md#css-hooks). The second test runs [axe](https://playwright.dev/docs/accessibility-testing) after the table appears. Check tab order, visible focus and keyboard operation separately.

## Compare screenshots

Capture the seeded page before any test changes an order. Use the same browser build, fonts and operating system for each comparison. Check both themes at widths your team uses. Mask changing dates without removing their space. Review the expected image, actual image and diff together before replacing a baseline.

## Read a failure

The configuration keeps a trace on failure. Open the trace with the `npx playwright show-trace` command in the failure report. Check the last successful action and its network response. If the server refused the request, match it to the application log. If the request succeeded, inspect the next page snapshot and the locator's matches.

## See also

- [Explanation of the request lifecycle](../../getting-started/how-it-works.md#request-lifecycle)
- [Testing guide for form submissions](forms.md)
- [Reference for accessibility](../../shared/renderer-contract.md#accessibility)
