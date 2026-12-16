// The panel's screenshot baselines (P64, P72): every kind of page and overlay of The Forge at 390 px with touch and at
// 1440 px with a mouse, in light and dark mode in Chromium and in light mode in WebKit, and at 1440 px in the compact
// density in Chromium's light mode. A page is shot whole in a window as tall as the page, so what sticks to the window
// stays in its place, and the top bar and the form's action bar are shot on their own besides; an overlay is shot
// without the page behind it.
//
// The seed dates its records from the day of the run, so whatever follows the calendar or the clock is masked here or
// hidden by `visual.css`. Reduced motion has the charts draw at once. The compact shots set the density on the shell's
// root, as `Panel::density(Density::Compact)` has the shell do. The screenshots come first in the run, on the seed as
// it is, and the `update snapshots` label on a pull request retakes them in CI, in Playwright's image.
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

/** What shows the day of the run, or follows the calendar or the clock, in `root`. */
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

for (const { width, height, touch, density, colorScheme, webkit } of VARIANTS) {
    const variant = `${colorScheme}-${width}${density === 'compact' ? '-compact' : ''}`;

    test.describe(`${colorScheme} at ${width} px, ${density}`, () => {
        test.skip(({ browserName }) => browserName === 'webkit' && !webkit, 'WebKit is shot in light mode alone');
        test.use({ colorScheme, viewport: { width, height }, isMobile: touch, hasTouch: touch });

        test.beforeEach(async ({ page }) => {
            if (density === 'compact') await compactDensity(page);
        });

        const options = (root: Page | Locator) => ({
            mask: dated(root),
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
                await expect(queue.getByRole('combobox', { name: 'Status' })).toHaveCount(10);
            }
            const full = await page.evaluate(() => document.documentElement.scrollHeight);
            await page.setViewportSize({ width, height: Math.max(height, full) });
            // The taller viewport exposes the comments queue's next page and its rows resize the columns.
            if (name === 'comments-selected') {
                await expect(page.getByRole('checkbox', { name: 'Select row' }).nth(10)).toBeAttached();
                await expect(page.getByRole('status').filter({ hasText: 'Loading more' })).toHaveCount(0);
            }
            await settle(page);
            await expect(page).toHaveScreenshot(`${name}-${variant}.png`, options(page));
            await page.setViewportSize({ width, height });
        };

        /** Compares one part of the page, an overlay or what sticks to the window, with its baseline. */
        const part = async (page: Page, name: string, part: Locator) => {
            await part.waitFor();
            await expect(part).toHaveScreenshot(`${name}-${variant}.png`, options(part));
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
            // The top bar is the `<header>` of the page's `<main>`, which is no landmark of its own, so its box is
            // read from the search button it holds, and shot as the window holds it over the scrolled page.
            await tab.evaluate(() => window.scrollTo(0, 600));
            const bar = await tab
                .getByRole('main')
                .getByRole('button', { name: /^Search/ })
                .first()
                .evaluate((search) => {
                    const { x, y, width, height } = search.closest('header')!.getBoundingClientRect();
                    return { x, y, width, height };
                });
            await expect(tab).toHaveScreenshot(`top-bar-${variant}.png`, { clip: bar, ...options(tab) });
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
            await expect(tab).toHaveScreenshot(`action-bar-${variant}.png`, { clip, ...options(tab) });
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
            await publish.getByText('Leave it empty to publish now.').waitFor();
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

// The lane's own check, deleted before the merge.
const observe = () => {
    const log: string[] = ((window as never as { observed: string[] }).observed = []);
    const name = ({ target: element, contentRect: { width, height } }: ResizeObserverEntry) => {
        let depth = 0;
        for (let at: Element | null = element; at; at = at.parentElement) depth += 1;
        return `${element.tagName}[${element.getAttribute('data-slot') ?? element.className.toString().slice(0, 50)}]@${depth} ${width.toFixed(2)}x${height.toFixed(2)}`;
    };
    const Native = window.ResizeObserver;
    let count = 0;
    window.ResizeObserver = class extends Native {
        constructor(callback: ResizeObserverCallback) {
            const id = (count += 1);
            const from = (new Error().stack ?? '').split('\n').slice(1, 4).join(' < ').replaceAll(location.origin, '');
            super((entries, observer) => {
                log.push(`${performance.now().toFixed(1)} #${id} ${entries.map(name).join(' | ').slice(0, 600)} {${from.slice(0, 200)}}`);
                callback(entries, observer);
            });
        }
    };
    window.addEventListener('error', (event) => log.push(`${performance.now().toFixed(1)} !!! ${event.message}`));
};

test.describe('probe', () => {
    test.use({ colorScheme: 'light', viewport: { width: 1440, height: 900 }, isMobile: false, hasTouch: false });

    for (let run = 0; run < 40; run += 1) {
        test(`an observer's leftovers ${run}`, async ({ page, errors }) => {
            errors.allow(/ResizeObserver/);
            await page.addInitScript(observe);
            await signIn(page, 'admin');
            await page.goto('/admin/forge/comments');
            await settle(page);
            await page.waitForTimeout(300);
            const log = await page.evaluate(() => (window as never as { observed: string[] }).observed);
            const at = log.findIndex((line) => line.includes('!!!'));
            if (at >= 0) console.log(`RUN ${run}\n${log.slice(Math.max(0, at - 24), at + 24).join('\n')}`);
            expect(at).toBe(-1);
        });
    }
});
