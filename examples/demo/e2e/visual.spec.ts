// Precision's screenshot baselines (P44): the login and password reset pages, the dashboard, the posts' and
// subscribers' lists, the post form, a post's View page, the Publish action's modal and the delete confirmation, in
// light and dark mode, on a phone (390 px) and a tablet (834 px), both touch, and a desktop (1440 px). The browser is
// Playwright's Linux image (playwright.config.ts), in UTC and US English, with reduced motion so that the charts draw
// at once. The seed dates its records from the day of the run, so whatever shows a date or follows the calendar is
// masked: every `<time>`, a chart's dates, the audience's monthly growth and this month's writer fees; the daily and
// weekly charts count back from the day of the run and stay. The screenshots come first in the run, on the seed as it
// is. `npx playwright test visual --update-snapshots` writes new baselines.
import type { Locator, Page } from '@playwright/test';

import { expect, logIn, test } from './support';

test.use({ timezoneId: 'UTC', locale: 'en-US', reducedMotion: 'reduce' });

const VIEWPORTS = [
    { width: 390, height: 844, touch: true },
    { width: 834, height: 1194, touch: true },
    { width: 1440, height: 900, touch: false },
];

/** The widget headed `heading`, found by its text, since a modal hides it from the accessibility tree. */
const widget = (page: Page, heading: string) =>
    page.getByText(heading, { exact: true }).locator('xpath=ancestor::section[1]');

/** What shows the day of the run, or follows the calendar, on `page`. */
const dated = (page: Page): Locator[] => [
    page.locator('time'),
    page.locator('.recharts-xAxis-tick-labels'),
    widget(page, 'Audience growth').locator('[data-slot=chart]'),
    widget(page, 'Writer fees this month').locator('dd'),
];

/**
 * Waits for the page's deferred props, its widgets and the parts that load once they scroll into view, such as a View
 * page's activity and relation managers, so that no skeleton shows, and then scrolls back to the top.
 */
async function settle(page: Page) {
    await page.waitForLoadState('networkidle');
    await page.evaluate(async () => {
        for (const skeleton of document.querySelectorAll('[data-slot=skeleton]')) {
            skeleton.scrollIntoView({ block: 'center' });
            for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
        }
    });
    await expect(page.locator('[data-slot=skeleton]')).toHaveCount(0);
    await page.evaluate(() => window.scrollTo(0, 0));
}

/** The row of the first seeded post that is still a draft, which offers Publish. */
const draft = (page: Page) =>
    page
        .locator('tbody tr[data-record-row]')
        .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
        .first();

for (const colorScheme of ['light', 'dark'] as const) {
    for (const { width, height, touch } of VIEWPORTS) {
        test.describe(`${colorScheme} at ${width} px`, () => {
            test.use({ colorScheme, viewport: { width, height }, isMobile: touch, hasTouch: touch });

            /** Compares the whole page, or only the viewport where a modal covers it, with its baseline. */
            const matches = async (page: Page, name: string, fullPage = true) => {
                await settle(page);
                await expect(page).toHaveScreenshot(`${name}-${colorScheme}-${width}.png`, {
                    fullPage,
                    mask: dated(page),
                });
            };

            test('the auth pages', async ({ page }) => {
                await page.goto('/admin/login');
                await matches(page, 'login');
                await page.goto('/admin/forgot-password');
                await matches(page, 'forgot-password');
            });

            test('the dashboard', async ({ page }) => {
                await logIn(page);
                await matches(page, 'dashboard');
            });

            test('the lists', async ({ page }) => {
                await logIn(page);
                await page.goto('/admin/posts');
                await matches(page, 'posts');
                await page.goto('/admin/subscribers');
                await matches(page, 'subscribers');
            });

            test('the post form and View page', async ({ page }) => {
                await logIn(page);
                await page.goto('/admin/posts/create');
                await matches(page, 'post-create');
                await page.goto('/admin/posts/1');
                await matches(page, 'post-view');
            });

            test('the modals', async ({ page }) => {
                await logIn(page);
                await page.goto('/admin/posts');
                await draft(page).getByRole('button', { name: 'Publish', exact: true }).click();
                await page.getByRole('dialog', { name: 'Publish' }).waitFor();
                await matches(page, 'publish-modal', false);
                await page.keyboard.press('Escape');
                await page.getByRole('dialog').waitFor({ state: 'detached' });
                await draft(page).getByRole('button', { name: 'Open actions' }).click();
                await page.getByRole('menuitem', { name: 'Delete' }).click();
                await page.getByRole('alertdialog').waitFor();
                await matches(page, 'delete-confirmation', false);
            });
        });
    }
}
