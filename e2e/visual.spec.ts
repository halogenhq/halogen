// Precision's screenshot baselines (P44): the login and password reset pages, the dashboard, the posts' and
// subscribers' lists, the post form, a post's View page, the Publish action's modal and the delete confirmation, in
// light and dark mode, on a phone (390 px) and a tablet (834 px), both touch, and a desktop (1440 px). The browser is
// Playwright's Linux image (playwright.config.ts), in UTC and US English, with reduced motion so that the charts draw
// at once. The seed dates its records from the day of the run, so whatever shows a date or follows the calendar is
// masked or hidden: every `<time>`, which `visual.css` holds at one width, the audience's monthly growth and this
// month's writer fees are masked, and `visual.css` hides a chart's dates; the daily and weekly charts count back from
// the day of the run and stay. The screenshots come first in the run, on the seed as it is. Each renderer has its own
// baselines, under its project's name, and `npx playwright test --project=react visual --update-snapshots` writes
// React's again.
import { fileURLToPath } from 'node:url';

import type { Locator, Page } from '@playwright/test';

import { cards, expect, logIn, records, test } from './support';

// The panel's CSP would refuse the style element that applies `visual.css`; `csp.spec.ts` covers the policy.
test.use({ timezoneId: 'UTC', locale: 'en-US', reducedMotion: 'reduce', bypassCSP: true });

const VIEWPORTS = [
    { width: 390, height: 844, touch: true },
    { width: 834, height: 1194, touch: true },
    { width: 1440, height: 900, touch: false },
];

/** The widget headed `heading` in `root`. */
const widget = (root: Page | Locator, heading: string) => root.getByRole('region', { name: heading, exact: true });

/** What shows the day of the run, or follows the calendar, in `root`. */
const dated = (root: Page | Locator): Locator[] => [
    root.getByRole('time', { includeHidden: true }),
    widget(root, 'Audience growth').getByRole('img', { includeHidden: true }),
    widget(root, 'Writer fees this month').getByRole('definition'),
];

/**
 * Waits for the page's deferred props, its widgets and the parts that load once they scroll into view, such as a View
 * page's activity and relation managers, so that no skeleton shows, and then scrolls back to the top.
 */
async function settle(page: Page) {
    await page.waitForLoadState('networkidle');
    // What still loads shows a skeleton: a part that is busy, or a widget's status that says it loads.
    await page.evaluate(async () => {
        for (const part of document.querySelectorAll('[aria-busy="true"], [role="status"][aria-label^="Loading "]')) {
            part.scrollIntoView({ block: 'center' });
            for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
        }
    });
    await expect(page.getByRole('status', { name: /^Loading / })).toHaveCount(0);
    await expect.poll(() => page.evaluate(() => document.querySelectorAll('[aria-busy="true"]').length)).toBe(0);
    await page.evaluate(() => window.scrollTo(0, 0));
}

/** The row, or on a phone the card, of the first seeded post that is still a draft, which offers Publish. */
const draft = (page: Page) =>
    records(page.getByRole('table', { name: 'Posts', exact: true }))
        .or(cards(page, 'Posts'))
        .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
        .first();

for (const colorScheme of ['light', 'dark'] as const) {
    for (const { width, height, touch } of VIEWPORTS) {
        test.describe(`${colorScheme} at ${width} px`, () => {
            test.use({ colorScheme, viewport: { width, height }, isMobile: touch, hasTouch: touch });

            /**
             * Compares the whole page, or a modal alone, with its baseline. A modal leaves out the page behind it,
             * whose table the click on a row's action scrolls by an amount of its own.
             */
            const matches = async (page: Page, name: string, modal?: Locator) => {
                await settle(page);
                await expect(modal ?? page).toHaveScreenshot(`${name}-${colorScheme}-${width}.png`, {
                    fullPage: !modal,
                    mask: dated(modal ?? page),
                    stylePath: fileURLToPath(new URL('visual.css', import.meta.url)),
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
                const publish = page.getByRole('dialog', { name: 'Publish' });
                // The date and time picker's chunk loads as the modal opens, behind a placeholder that marks nothing busy.
                await publish.getByText('Leave it empty to publish now.').waitFor();
                await matches(page, 'publish-modal', publish);
                await page.keyboard.press('Escape');
                await page.getByRole('dialog').waitFor({ state: 'detached' });
                await draft(page).getByRole('button', { name: 'Open actions' }).click();
                await page.getByRole('menuitem', { name: 'Delete' }).click();
                await matches(page, 'delete-confirmation', page.getByRole('alertdialog'));
            });
        });
    }
}
