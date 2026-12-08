import { chromium } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
const base = 'http://127.0.0.1:8191';
const [, , path, scheme = 'light'] = process.argv;
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
const page = await context.newPage();
await page.goto(base + '/admin/login');
await page.getByLabel('Email address').fill('test@example.com');
await page.getByLabel('Password', { exact: true }).fill('password');
await page.getByRole('button', { name: 'Log in' }).click();
await page.waitForURL(base + '/admin');
await page.goto(base + path);
await page.waitForLoadState('networkidle');
await page.waitForTimeout(1000);
const results = await new AxeBuilder({ page }).withRules(['color-contrast', 'button-name']).analyze();
for (const v of results.violations)
    for (const n of v.nodes) console.log(v.id, n.target.join(' | '), '\n  ', n.html.slice(0, 400), '\n  ', n.failureSummary.slice(0, 300));
await browser.close();
