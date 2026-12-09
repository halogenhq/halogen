---
title: Test in a browser
description: Run browser scenarios against your panel on a private port with a database created for the run.
type: how-to
related:
  - testing/set-up
  - panels/accessibility
  - extending/custom-components
  - actions/optimistic
prerequisites:
  - testing
---

Test browser interactions against a running panel with Playwright, a dedicated database and a private port.

Before you start: [Set up tests](set-up.md) for the server behavior your scenarios depend on.

## Choose what needs a browser

Use browser scenarios for behavior that page-prop and HTTP assertions cannot establish:

- keyboard shortcuts, command-palette navigation and table dialogs;
- [optimistic changes](../actions/optimistic.md), including rollback after a refused write;
- rendering and interaction in [custom components](../extending/custom-components.md), pages and elements;
- live-field interactions, presence and communication between browsers;
- passkey ceremonies with a virtual authenticator;
- layout, screenshots and accessibility at different viewport widths.

Keep policy, validation and database assertions in feature tests.

## Add a Playwright workspace

Create an `e2e/` package from the application root:

```shell
mkdir e2e
cd e2e
npm init -y
npm install --save-dev @playwright/test @axe-core/playwright eslint-plugin-playwright oxlint
npm pkg set type=module 'scripts.e2e=playwright test' 'scripts.check=oxlint --deny-warnings'
npx playwright install chromium
```

Commit the lock file. Run the remaining commands from the application root.

## Serve the panel on a private port

Use Playwright's [web server configuration](https://playwright.dev/docs/test-webserver) to migrate, seed and serve the test application:

```ts {title="e2e/playwright.config.ts"}
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { defineConfig } from '@playwright/test';

const port = Number(process.env.E2E_PORT ?? 8001);
const database = process.env.DATABASE_URL;
if (!database) throw new Error('Set DATABASE_URL to a database created for the run.');
const target = process.env.CARGO_TARGET_DIR
    ?? fileURLToPath(new URL('../target', import.meta.url));
const shop = join(target, 'debug', 'halogen-shop');

export default defineConfig({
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

Choose a free port at 8001 or above. Build Shop from its application directory, create the run's database and start the suite:

```shell
cargo build
createdb -h 127.0.0.1 shop_e2e
E2E_PORT=8001 DATABASE_URL=postgres://127.0.0.1/shop_e2e npm --prefix e2e run e2e
```

Set the application's encryption key with `cargo run -- key:generate` before authenticated scenarios. The required `DATABASE_URL` environment variable selects the run's database before `migrate:fresh`; point it only at a disposable database.

The deterministic seed supplies shared fixtures, so this configuration uses one worker. After Playwright stops the server, remove the database with `dropdb -h 127.0.0.1 shop_e2e`.

## Find elements as a user does

Use role, label and text [locators](https://playwright.dev/docs/locators) to exercise the visible interface:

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

    const orders = page.getByRole('table');
    const row = orders.getByRole('row').nth(1);
    const number = await row.getByRole('cell', { name: /^#\d+$/ }).innerText();
    await row.getByRole('button', { name: 'Mark as shipped' }).click();

    await expect(page.getByText(`Order ${number} shipped.`, { exact: true })).toBeVisible();
    await page.goto('/admin/orders?tab=shipped');
    const shipped = page.getByRole('row').filter({ hasText: number });
    await expect(shipped.getByText('Shipped', { exact: true })).toBeVisible();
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

The shipping action updates the row optimistically. After success, the Pending tab excludes it, so the scenario checks the Shipped tab. For a rollback scenario, arrange for the server to refuse the run after the list opens, then check that the row returns with the refusal toast.

Enforce semantic locators through oxlint's JavaScript plugin support:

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

The `allowed` selectors are explicit contract hooks. Use them only for scenarios that check those hooks; ordinary interactions should find controls by their accessible names.

## Compare screenshots

Keep the browser and rendering environment consistent with the screenshot baselines. A Playwright Linux container can serve a browser through `playwright run-server`, with the suite connecting through `connectOptions`.

Mask changing values with `toHaveScreenshot` options or hide them with a stylesheet. Capture relevant phone, tablet and desktop widths in light and dark. When an intended visual change requires `--update-snapshots`, review each resulting image. Playwright's [visual comparison guide](https://playwright.dev/docs/test-snapshots) describes baseline handling.

## Read a failure

Open retained traces from `test-results/` with `npx playwright show-trace` to inspect page state, network traffic and console output for each step. Screenshot failures include expected, actual and diff images. Capture server stderr, for example with `2> e2e/server.log` in the web-server command, to inspect request failures alongside the trace.

## See also

- Guide: [Set up tests](set-up.md)
- Concept: [Accessibility](../panels/accessibility.md)
- Guide: [Show changes before the server answers](../actions/optimistic.md)
- Playwright: [Web server configuration](https://playwright.dev/docs/test-webserver)
- Playwright: [Locators](https://playwright.dev/docs/locators)
- Playwright: [Visual comparisons](https://playwright.dev/docs/test-snapshots)
