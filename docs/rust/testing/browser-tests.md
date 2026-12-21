---
title: Test in a browser
description: Run semantic browser scenarios on an isolated database and a private port.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Use a browser for behavior that HTTP props cannot prove: focus, keys, optimistic rollback, custom controls, presence, passkeys and layout. Keep policy and storage checks in [feature tests](set-up.md).

## Choose what needs a browser

Choose a user-visible workflow and its failure path. For an optimistic action, arrange a server refusal after the list loads, then verify rollback and the refusal toast. Cover keyboard behavior and accessibility alongside pointer interaction.

## Add a Playwright workspace

Create an application-owned `e2e` package and commit its dependency lock. Install the browser and use Playwright’s web-server lifecycle to manage only the server started by this suite.

```shell
mkdir e2e
cd e2e
npm init -y
npm install --save-dev @playwright/test @axe-core/playwright eslint-plugin-playwright oxlint
npm pkg set type=module 'scripts.e2e=playwright test' 'scripts.check=oxlint --deny-warnings'
npx playwright install chromium
```

## Serve the panel on a private port

Build the application before starting the suite. Require an explicit disposable database before running destructive migrations. Use a free port from 8001 upward, generate the application key and seed deterministic fixtures.

Run one worker when scenarios share that seed. Let Playwright stop its server, then delete the run-owned database. Never point `migrate:fresh` at a database holding data you need.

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

```shell
cargo build
createdb -h 127.0.0.1 shop_e2e
E2E_PORT=8001 DATABASE_URL=postgres://127.0.0.1/shop_e2e npm --prefix e2e run e2e
```

## Find elements as a user does

Locate controls by role, label and visible text. The shipping scenario checks the Shipped tab after success because the Pending tab removes the order. Use public `data-halogen` hooks only when testing the hooks themselves.

Run axe for automated accessibility checks and inspect keyboard and visual behavior separately. Enforce semantic selectors with the Playwright lint rule.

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

## Compare screenshots

Pin the rendering environment to the baseline browser, operating system and fonts. Mask changing content while preserving layout. Capture relevant widths in light and dark, and inspect each changed image before accepting a baseline update.

## Read a failure

Open the retained trace to inspect page state, requests and console output. Compare expected, actual and diff screenshots. Capture server stderr alongside the browser trace to distinguish a failed request from a rendering failure.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
