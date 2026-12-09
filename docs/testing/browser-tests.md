---
title: Test in a browser
description: Run end-to-end scenarios of your own panel in a headless browser, against a server on a private port and a database made for the run.
type: how-to
related:
  - testing/set-up
  - panels/accessibility
  - extending/custom-components
  - actions/optimistic
prerequisites:
  - testing
---

Test what the browser decides without asking the server, such as key bindings, an optimistic change that rolls back, and what your own components draw, with Playwright scenarios against your panel.

Before you start: [Set up tests](set-up.md). A feature test reaches every decision the server makes, so a browser test covers only what a feature test can't.

## Choose what needs a browser

Feature tests are faster, run in parallel, and reach the policies, validation and writes. Write a scenario for what only the browser does:

- key bindings, the command palette, the column manager and the **Views** menu's dialogs;
- an [optimistic](../actions/optimistic.md) change that shows at once and rolls back when the server refuses it;
- what a [custom component](../extending/custom-components.md), a custom page or a custom element draws, and the props it sends back;
- a live field's round trip as the user types, the forms' presence, and what one browser tells another;
- a passkey's ceremony, which needs a virtual authenticator;
- the layout at each width, and an accessibility check of each page.

## Add a Playwright workspace

Keep the scenarios in a workspace of their own, `e2e/`, with Playwright, axe and the selector lint:

```json {title="e2e/package.json"}
{
    "name": "shop-e2e",
    "private": true,
    "type": "module",
    "scripts": {
        "e2e": "playwright test",
        "check": "oxlint --deny-warnings"
    },
    "devDependencies": {
        "@axe-core/playwright": "^4.14.1",
        "@playwright/test": "^1.65.2",
        "eslint-plugin-playwright": "^2.12.2",
        "oxlint": "^1.96.0"
    }
}
```

Install it and Playwright's Chromium:

```shell
cd e2e
npm install
npx playwright install chromium
```

## Serve the panel on a private port

Playwright's `webServer` starts your application before the scenarios: it migrates and seeds a database made for the run, then serves on a port of its own, never the one your development server or anyone else's uses:

```ts {title="e2e/playwright.config.ts"}
import { fileURLToPath } from 'node:url';

import { defineConfig } from '@playwright/test';

// A free port of the run's own, and a database created for it,
// which `migrate:fresh` empties.
const port = Number(process.env.E2E_PORT ?? 8001);
const database = process.env.DATABASE_URL;
if (!database) throw new Error('Set DATABASE_URL to a database created for the run.');
const shop = fileURLToPath(new URL('../target/debug/halogen-shop', import.meta.url));

export default defineConfig({
    // The scenarios share one seed and count what they read, so they run one at a time.
    workers: 1,
    forbidOnly: !!process.env.CI,
    use: {
        baseURL: `http://localhost:${port}`,
        browserName: 'chromium',
        trace: 'retain-on-failure',
    },
    webServer: {
        command: [
            `"${shop}" migrate:fresh --seed --force`,
            `exec "${shop}" serve --port ${port}`,
        ].join(' && '),
        cwd: '..',
        url: `http://localhost:${port}/admin/login`,
        env: {
            APP_URL: `http://localhost:${port}`,
            BCRYPT_ROUNDS: '4',
            DATABASE_URL: database,
            QUEUE_CONNECTION: 'sync',
        },
        timeout: 180_000,
    },
});
```

Build the application, create the run's database, and run the scenarios:

```shell
cargo build
createdb -h 127.0.0.1 shop_e2e
DATABASE_URL=postgres://127.0.0.1/shop_e2e npm --prefix e2e run e2e
```

The application needs an `APP_KEY` in its `.env`, as `cargo run -- key:generate` writes one; without it, every request answers `400`. The URL comes from the environment rather than `.env`, so a run can't empty the database you work in. The seed is deterministic, as Shop's is, so a scenario reads the same records on every run, and logs in as one of the seeded users.

## Find elements as a user does

Find each element by its role, its label and its text, as a user and assistive technology find it: `getByRole`, `getByLabel` and `getByText`. A CSS class or an element's name belongs to one renderer's markup and changes with it, so a scenario that names one breaks on a release that changes nothing you see:

```ts {title="e2e/orders.spec.ts"}
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

async function logIn(page: Page, email: string) {
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL('/admin');
}

test('a member of the staff ships a pending order from its row', async ({ page }) => {
    await logIn(page, 'staff@example.com');
    await page.goto('/admin/orders?tab=pending');

    const orders = page.getByRole('table', { name: 'Orders' });
    const row = orders.getByRole('row').nth(1);
    await row.getByRole('button', { name: 'Mark as shipped' }).click();

    await expect(row.getByText('Shipped')).toBeVisible();
    await expect(page.getByText(/^Order #\d+ shipped\.$/)).toBeVisible();
});

test('the orders list has no accessibility violation', async ({ page }) => {
    await logIn(page, 'staff@example.com');
    await page.goto('/admin/orders');

    const results = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag22aa'])
        .analyze();
    expect(results.violations).toEqual([]);
});
```

**Mark as shipped** is [optimistic](../actions/optimistic.md), so the row shows the order shipped before the server answers, and the toast follows once it does. A scenario of the rollback refuses the run on the server first, as a policy that changed since the list opened, and checks that the row goes back with the refusal's toast.

Enforce the rule with `eslint-plugin-playwright`'s `playwright/no-raw-locators`, through oxlint's JavaScript plugins, so `npm run check` fails on a raw selector:

```json {title="e2e/.oxlintrc.json"}
{
    "jsPlugins": ["eslint-plugin-playwright"],
    "categories": { "correctness": "off" },
    "rules": {
        "playwright/no-raw-locators": [
            "error",
            { "allowed": ["[data-halogen-table]", "[data-halogen-form]"] }
        ]
    }
}
```

A `data-halogen-*` hook, such as `[data-halogen-table]`, serves as a selector only where the scenario checks the hook itself, which the rule's `allowed` list names.

## Compare screenshots

Rendering differs between operating systems and CPUs, so take screenshot baselines from one browser wherever the suite runs: Playwright's Linux image, which `npx playwright run-server` serves from Docker, and which a project's `connectOptions` connects to. Then:

- mask or hide what changes between runs, such as dates relative to now, with `toHaveScreenshot`'s `mask`, or a stylesheet that hides them;
- take each page at the widths your users work at, as a phone, a tablet and a desktop, in light and dark;
- after a change meant to alter the look, take the baselines again with `--update-snapshots`, and look at every image before committing it.

## Read a failure

A failing scenario leaves a trace in `test-results/`, which `npx playwright show-trace` opens with each step's page, network and console. A failing screenshot leaves the expected, actual and diff images beside it. The server's log is the web server's output: send its stderr to a file of the run, as `2> e2e/server.log` in the command, to read a request's error.

## See also

- Guide: [Set up tests](set-up.md)
- Concept: [Accessibility](../panels/accessibility.md)
- Guide: [Show changes before the server answers](../actions/optimistic.md)
- Playwright: [Best practices](https://playwright.dev/docs/best-practices)
