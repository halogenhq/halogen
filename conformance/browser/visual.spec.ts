// The panel's screenshot baselines (P64, P72): every kind of page and overlay of The Forge at 390 px with touch and at
// 1440 px with a mouse, in light and dark mode in Chromium and in light mode in WebKit, and at 1440 px in the compact
// density in Chromium's light mode. A page is shot whole in a window as tall as the page, so what sticks to the window
// stays in its place, and the top bar and the form's action bar are shot on their own besides; an overlay is shot
// without the page behind it.
//
// The seed dates its records from the day of the run, so whatever follows the calendar or the clock is masked here or
// hidden by `visual.css`. Neither framework moves a served application's clock, which only their tests can travel.
// Reduced motion has the charts draw at once. The compact shots set the density on the shell's root, as
// `Panel::density(Density::Compact)` has the shell do. The screenshots come first in the run, on the seed as it is, and
// the `update snapshots` label on a pull request retakes them in CI, in Playwright's image. Each comparison is soft, so
// one run reports every screenshot that differs.
import { fileURLToPath } from 'node:url';

import type { Locator, Page } from '@playwright/test';

import { cards, compactDensity, expect, openDashboard, records, signIn, test, toast } from './support';

// The panel's CSP would refuse the style element that applies `visual.css`; `csp.spec.ts` covers the policy.
test.use({ timezoneId: 'UTC', locale: 'en-US', reducedMotion: 'reduce', bypassCSP: true });

// WebKit's shots hold what its engine draws apart from Chromium, which neither the scheme nor the density changes.
const VARIANTS = [
    { width: 390, height: 844, touch: true, density: 'comfortable', colorScheme: 'light', webkit: true },
    { width: 390, height: 844, touch: true, density: 'comfortable', colorScheme: 'dark', webkit: false },
    { width: 1440, height: 900, touch: false, density: 'comfortable', colorScheme: 'light', webkit: true },
    { width: 1440, height: 900, touch: false, density: 'comfortable', colorScheme: 'dark', webkit: false },
    { width: 1440, height: 900, touch: false, density: 'compact', colorScheme: 'light', webkit: false },
] as const;

/** The widget headed `heading` in `root`. */
const widget = (root: Page | Locator, heading: string) => root.getByRole('region', { name: heading, exact: true });

/**
 * What shows the day of the run, or follows the calendar or the clock, in `root`, and the photos' thumbnails, which each
 * implementation resizes with its own image library, so that one baseline holds both. The daily charts count back from the day
 * of the run, and a list grouped by day heads each group's summary with its date, in a cell as wide as its columns.
 */
const masked = (root: Page | Locator): Locator[] => [
    root.getByRole('time', { includeHidden: true }),
    widget(root, 'Audience growth').getByRole('img', { includeHidden: true }),
    widget(root, 'New subscribers').getByRole('img', { includeHidden: true }),
    // Shown ones alone: a chart's table of data, closed under its drawing, heads its rows with dates too.
    root.getByRole('rowheader').filter({ hasText: /\b\d{4}\b/ }),
    widget(root, 'Writer fees this month').getByRole('definition'),
    root
        .locator('[data-halogen-field]')
        .filter({ has: root.getByText('Photos', { exact: true }) })
        .getByAltText('', { exact: true }),
];

/**
 * Waits for the page's deferred props, its widgets and the parts that load once they scroll into view, such as a View
 * page's activity and relation managers, so that no skeleton shows, with the pointer in the window's empty corner, and
 * then scrolls back to the top.
 */
async function settle(page: Page) {
    // A control under the pointer draws its hover, and where the last click left the pointer follows the layout. It moves
    // first, so that whatever the move has the browser draw again is drawn before the shot.
    await page.mouse.move(0, 0);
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

for (const { width, height, touch, density, colorScheme, webkit } of VARIANTS) {
    const variant = `${colorScheme}-${width}${density === 'compact' ? '-compact' : ''}`;

    test.describe(`${colorScheme} at ${width} px, ${density}`, () => {
        test.skip(({ browserName }) => browserName === 'webkit' && !webkit, 'WebKit is shot in light mode alone');
        test.use({ colorScheme, viewport: { width, height }, isMobile: touch, hasTouch: touch });

        test.beforeEach(async ({ page }) => {
            if (density === 'compact') await compactDensity(page);
        });

        const options = (root: Page | Locator) => ({
            mask: masked(root),
            stylePath: fileURLToPath(new URL('visual.css', import.meta.url)),
        });

        // The page takes the screenshot's styles before it is measured, since they can change its height, as a `<time>`
        // that wraps in a phone's card.
        const page = async (page: Page, name: string) => {
            await page.addStyleTag({ path: fileURLToPath(new URL('visual.css', import.meta.url)) });
            await settle(page);
            // The queue's cards can still be loading after the widget's request finishes. Measure all ten rows.
            if (name === 'dashboard') {
                const queue = widget(page, 'Pending comments');
                await expect(queue.getByRole('button', { name: 'Approve', exact: true })).toHaveCount(10);
            }
            // The page's height, measured once its fonts are in and its layout has held for a frame, up to its next whole
            // pixel. The text's line heights leave a fraction, which `scrollHeight` snaps to either side from one run to
            // the next: the issue wizard measured 951 px in some runs and 952 px in others.
            const measure = () =>
                page.evaluate(async () => {
                    await document.fonts.ready;
                    for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
                    const root = document.documentElement;
                    return Math.max(root.scrollHeight, Math.ceil(root.getBoundingClientRect().height));
                });
            // A part can lay out a while after the page has settled, as a phone list's cards do, which once measured the
            // posts at 1,005 px: the height counts once two readings agree.
            const held = async () => {
                let last = await measure();
                await expect
                    .poll(
                        async () => {
                            const now = await measure();
                            const same = now === last;
                            last = now;
                            return same;
                        },
                        { message: `${name}'s height holds` },
                    )
                    .toBe(true);
                return last;
            };
            const full = await held();
            await page.setViewportSize({ width, height: Math.max(height, full) });
            // The taller viewport exposes the comments queue's next page and its rows resize the columns.
            if (name === 'comments-selected') {
                await expect(page.getByRole('checkbox', { name: 'Select row' }).nth(10)).toBeAttached();
                await expect(page.getByRole('status').filter({ hasText: 'Loading more' })).toHaveCount(0);
            }
            await settle(page);
            // The form's action bar rests in a window as tall as the page, and drops its line a frame or more later.
            await expect(page.locator('[data-sticky-action-bar][data-stuck]')).toHaveCount(0);
            await expect.soft(page).toHaveScreenshot(`${name}-${variant}.png`, options(page));
            await page.setViewportSize({ width, height });
        };

        /** Compares one part of the page, an overlay or what sticks to the window, with its baseline. */
        const part = async (page: Page, name: string, part: Locator) => {
            await part.waitFor();
            await expect.soft(part).toHaveScreenshot(`${name}-${variant}.png`, options(part));
        };

        test('the auth pages', async ({ page: tab }) => {
            await tab.goto('/admin/login');
            await page(tab, 'login');
            await tab.goto('/admin/forgot-password');
            await page(tab, 'forgot-password');
        });

        test('the dashboard and the top bar', async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await openDashboard(tab);
            await page(tab, 'dashboard');
            // The top bar is no landmark of its own, so it is found by its CSS hook, and shot as the window holds it over
            // the scrolled page. Its own parts alone are masked: the mask of a dated part that scrolled under it would
            // cover it.
            await tab.evaluate(() => window.scrollTo(0, 600));
            const header = tab.locator('[data-halogen-topbar]');
            const bar = (await header.boundingBox())!;
            await expect.soft(tab).toHaveScreenshot(`top-bar-${variant}.png`, { clip: bar, ...options(header) });
        });

        // The window's top, where the line crosses the sidebar and the page. The other screenshots hide the indicator.
        test("the environment's line and badge", async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await openDashboard(tab);
            await settle(tab);
            const header = tab.locator('[data-halogen-topbar]');
            await expect(header.getByText('Environment: Local')).toBeAttached();
            const bar = (await header.boundingBox())!;
            const clip = { x: 0, y: 0, width, height: bar.y + bar.height };
            await expect.soft(tab).toHaveScreenshot(`environment-${variant}.png`, { clip, mask: masked(header) });
        });

        test('the lists', async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/posts');
            await page(tab, 'posts');
            await tab.goto('/admin/forge/posts?search=no+post+has+this+title');
            await page(tab, 'posts-empty');
            await tab.goto('/admin/forge/subscribers');
            await page(tab, 'subscribers');
        });

        test("the filters' popover and the selection bar", async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/comments');
            await settle(tab);
            // A phone's list holds its filters in the View button's bottom sheet, with the sort and the columns.
            await tab.getByRole('button', width < 768 ? { name: 'View', exact: true } : { name: /^Filters/ }).click();
            // The filters' fields load as chunks of their own and show a placeholder until they do.
            const filters = tab.getByRole('dialog');
            await filters.getByRole('button', { name: /^Post / }).waitFor();
            await filters.getByRole('textbox', { name: 'From', exact: true }).waitFor();
            await part(tab, 'filters', filters);
            await tab.keyboard.press('Escape');
            await tab.getByRole('dialog').waitFor({ state: 'detached' });
            // The first comment's row, or on a phone its card, under its day's heading.
            await tab.getByRole('checkbox', { name: 'Select row' }).first().check();
            await page(tab, 'comments-selected');
        });

        test('the post forms and View page', async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/posts/create');
            await page(tab, 'post-create');
            await tab.goto('/admin/forge/posts/1/edit');
            await page(tab, 'post-edit');
            await settle(tab);
            // Shot where the window holds it over the form, stuck under its edge, as the top bar is: an element's shot
            // scrolls the bar into view, to its place at the form's end, where it rests.
            const bar = tab.locator('[data-sticky-action-bar]');
            await expect(bar).toHaveAttribute('data-stuck');
            const clip = await bar.evaluate((stuck) => {
                const { x, y, width, height } = stuck.getBoundingClientRect();
                return { x, y, width, height };
            });
            await expect.soft(tab).toHaveScreenshot(`action-bar-${variant}.png`, { clip, ...options(tab) });
            await tab.goto('/admin/forge/posts/1');
            await page(tab, 'post-view');
        });

        test('a wizard, a repeater and relation managers', async ({ page: tab }) => {
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/issues/create');
            await page(tab, 'issue-wizard');
            await tab.goto('/admin/forge/meetups/1/edit');
            await page(tab, 'meetup-repeater');
            // The seeded author's edit page, with their posts and reviews under the form.
            await tab.goto('/admin/forge/staff?search=author%40example.com');
            await records(tab.getByRole('table', { name: 'Staff', exact: true }))
                .or(cards(tab, 'Staff'))
                .first()
                .getByRole('link')
                .first()
                .click();
            await tab.waitForURL(/\/admin\/forge\/staff\/\d+\/edit/);
            await page(tab, 'staff-relation-managers');
        });

        test('the modals, the command palette and a toast', async ({ page: tab, context, browserName }) => {
            // WebKit knows no clipboard-write permission, and writes to the clipboard on a click without one.
            await context.grantPermissions(
                browserName === 'webkit' ? ['clipboard-read'] : ['clipboard-read', 'clipboard-write'],
            );
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/posts');
            await settle(tab);
            await draft(tab).getByRole('button', { name: 'Publish', exact: true }).click();
            const publish = tab.getByRole('dialog', { name: 'Publish' });
            // The date and time picker's chunk loads as the modal opens, behind a placeholder that marks nothing busy.
            await publish.getByText('The date readers see, now if empty. To publish later, choose Schedule instead.').waitFor();
            await part(tab, 'publish-modal', publish);
            await tab.keyboard.press('Escape');
            await tab.getByRole('dialog').waitFor({ state: 'detached' });
            await draft(tab).getByRole('button', { name: 'Open actions' }).click();
            await tab.getByRole('menuitem', { name: 'Delete' }).click();
            await part(tab, 'delete-confirmation', tab.getByRole('alertdialog'));
            await tab.keyboard.press('Escape');
            await tab.getByRole('alertdialog').waitFor({ state: 'detached' });

            await tab.keyboard.press('ControlOrMeta+k');
            await part(tab, 'command-palette', tab.getByRole('dialog', { name: 'Command palette' }));
            await tab.keyboard.press('Escape');

            await tab.goto('/admin/forge/posts/1');
            await settle(tab);
            await tab.getByRole('button', { name: 'Copy Slug' }).click();
            await part(tab, 'toast', toast(tab, 'Copied to the clipboard'));
        });

        test('the error page and the collapsed sidebar', async ({ page: tab, errors }) => {
            errors.allow(/404/);
            await signIn(tab, 'admin');
            await tab.goto('/admin/forge/posts/999999999');
            await page(tab, 'not-found');
            // Below the sidebar's breakpoint, lg's 1024 px, the toggle opens it over the page instead.
            if (width < 1024) return;
            await tab.goto('/admin/forge');
            await tab.getByRole('main').getByRole('button', { name: 'Toggle Sidebar' }).click();
            await expect(tab.getByRole('main').getByRole('button', { name: 'Toggle Sidebar' })).toHaveAttribute(
                'aria-expanded',
                'false',
            );
            await page(tab, 'sidebar-collapsed');
        });
    });
}
