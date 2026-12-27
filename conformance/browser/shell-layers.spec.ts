// The shell's sticky layers and loading, which jsdom can't lay out: a control that Tab or Shift+Tab focuses never sits
// under the top bar, a table's header, the form's section links or the action bar (UX-006, WCAG 2.4.11), and the rich
// editor's toolbar sticks under the section links (UX-019); the user menu leaves the top bar's actions where they were,
// in WebKit too (UX-007); on a phone the sub-navigation fades where it scrolls and the sidebar's badges sit in their
// item's middle (UX-055, UX-058); avatars' rings follow their corners (UX-059); the loading shell's sidebar is the
// app's (UX-061), the tenant menu holds its place (UX-062) and the Redirects plugin's notice paints with the post's
// edit page rather than pushing it down (UX-051); an error page leads a logged-in user home by its name (UX-014,
// UX-081); the action bar takes the page's tone (UX-082) and the impersonation banner keeps its button on its row
// (UX-084); a table's header stays above the rows that scroll under it, its pinned cells above the cells that scroll
// beside them, every cell of it opaque. It changes no data.
import type { Locator, Page } from '@playwright/test';

import { expect, openDashboard, redirectsNotice, signIn, test } from './support';

/**
 * How much of the focused element's box the elements over it hide, as the share of its middle and the middles of its
 * top and bottom edges they cover, or `null` while nothing in sight has the focus. A sticky layer spans the page, so
 * it covers an edge's middle as soon as it covers the edge, which a rounded corner would leave outside the element.
 * A rich editor's focus is its caret's line, since its box may run past the window while the caret shows.
 */
function hiddenFocus(page: Page) {
    return page.evaluate(() => {
        const caretLine = () => {
            const selection = getSelection();
            if (!selection?.rangeCount) return null;
            const node = selection.getRangeAt(0).startContainer;
            return (node instanceof Element ? node : node.parentElement)?.getBoundingClientRect() ?? null;
        };
        const element = document.activeElement;
        if (!element || element === document.body) return null;
        const caret = element instanceof HTMLElement && element.isContentEditable ? caretLine() : null;
        const box = caret ?? element.getBoundingClientRect();
        if (box.width === 0 || box.height === 0) return null;
        const middle = box.left + box.width / 2;
        const points = [
            [middle, box.top + box.height / 2],
            [middle, box.top + 2],
            [middle, box.bottom - 2],
        ];
        const covered = points.filter(([x, y]) => {
            const top = document.elementFromPoint(x, y);
            // The arrow of the control's own tooltip touches its edge.
            return top !== null && top !== element && !element.contains(top) && !top.closest('[role="tooltip"]');
        });
        return covered.length / points.length;
    });
}

/**
 * The header cells of `table` that something else paints over, or that let the rows show through, at the middle of
 * each one that its scrolling box shows. A cell is opaque when its background's alpha is 1, as `rgb()` or `/ 1`
 * writes it.
 */
function coveredHeaderCells(table: Locator) {
    return table.locator('[data-halogen-table-header]').evaluate((head) =>
        [...head.querySelectorAll('th')]
            .filter((th) => th.checkVisibility())
            .flatMap((th) => {
                const box = th.getBoundingClientRect();
                const view = th.closest('table')?.parentElement?.getBoundingClientRect();
                const x = box.left + box.width / 2;
                if (!view || x < Math.max(view.left, 0) || x > Math.min(view.right, innerWidth)) return [];
                const top = document.elementFromPoint(x, box.top + box.height / 2);
                const background = getComputedStyle(th).backgroundColor;
                const slash = /\/\s*([\d.]+%?)\s*\)$/.exec(background)?.[1];
                const alpha = slash ?? /^rgba\([^)]*,\s*([\d.]+)\)$/.exec(background)?.[1];
                const opaque = alpha === undefined || parseFloat(alpha) === (alpha.endsWith('%') ? 100 : 1);
                const name = th.textContent?.trim() || th.dataset.column || 'a cell without a label';
                const over = top?.closest('td') ? 'a row' : top?.tagName;
                const under = top && head.contains(top) ? [] : [`${name} lies under ${over}`];
                return [...under, ...(opaque ? [] : [`${name} shows the rows through ${background}`])];
            }),
    );
}

/** Scrolls the page until `table`'s header has followed it under the top bar. */
async function stickHeader(table: Locator) {
    await table.evaluate((element) => {
        const bar = document.querySelector('main > header')?.getBoundingClientRect().bottom ?? 0;
        document.scrollingElement?.scrollBy(0, element.getBoundingClientRect().top - bar + 160);
    });
    const header = table.locator('[data-halogen-table-header]');
    const offset = () =>
        header.evaluate((head) => parseFloat(getComputedStyle(head).getPropertyValue('--table-head-offset')) || 0);
    await expect.poll(offset).toBeGreaterThan(0);
}

/** Tabs through the page `count` times, and checks that no focused control hides under a sticky layer. */
async function walk(page: Page, count: number, key = 'Tab') {
    for (let step = 0; step < count; step += 1) {
        await page.keyboard.press(key);
        // A table's header follows a scroll in the next frame.
        await expect
            .poll(async () => (await hiddenFocus(page)) ?? 0, `step ${step}: the focused control shows`)
            .toBe(0);
    }
}

test('the focus stays clear of the sticky layers', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).focus();
    await walk(page, 60);

    await page.goto('/admin/forge/posts/58/edit');
    await page.getByRole('button', { name: 'Save changes' }).focus();
    await walk(page, 40, 'Shift+Tab');

    // The section links show while the post form's sections stack, in a form narrower than its row's 48rem.
    await page.setViewportSize({ width: 760, height: 900 });
    const links = page.getByRole('navigation', { name: 'Contents' });
    await links.waitFor();
    // The Tags input, a toolbar of its chips, comes first in the form.
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Content' });
    await toolbar.scrollIntoViewIfNeeded();
    await page.mouse.wheel(0, 600);
    // The wheel's scroll goes on after the call.
    await expect(async () => {
        const [nav, bar] = [await links.boundingBox(), await toolbar.boundingBox()];
        expect(bar!.y, "the editor's toolbar sticks under the section links").toBeGreaterThanOrEqual(
            nav!.y + nav!.height - 1,
        );
    }).toPass({ timeout: 5000 });
});

test("a row that takes the focus stays clear of its table's header", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 640 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    const menus = page.getByRole('button', { name: /^Open actions for / });
    await menus.last().focus();
    await walk(page, 60, 'Shift+Tab');
});

// The header moves with the page as each of its cells, since WebKit stacks no table section of its own: there a header
// that moved as one drew under the rows' pinned and positioned cells.
test("a table's header stays above its rows, and its pinned cells above the cells beside them", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 700 });
    await signIn(page, 'admin');
    // 25 rows, so each list runs past the window however short the rows that other tests put at its top.
    for (const [path, name] of [
        ['/admin/forge/comments?tab=approved&per_page=25', 'Comments'],
        ['/admin/forge/posts?per_page=25', 'Posts'],
        ['/admin/forge', 'Pending comments'],
    ] as const) {
        await page.goto(path);
        const table = page.getByRole('table', { name, exact: true });
        await expect(table.getByRole('row').nth(1)).toBeVisible();
        await stickHeader(table);
        expect(await coveredHeaderCells(table), `${name}'s header, scrolled down`).toEqual([]);
        // Sideways too, where the rows scroll under the pinned cells.
        const sideways = await table.evaluate((element) => {
            const box = element.parentElement;
            if (!box || box.scrollWidth <= box.clientWidth) return false;
            box.scrollLeft = box.scrollWidth;
            return true;
        });
        if (sideways) expect(await coveredHeaderCells(table), `${name}'s header, scrolled sideways`).toEqual([]);
    }
});

test("the user menu leaves the top bar's actions in place", async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    // The top bar sits in the page's main landmark, so it is no banner.
    const search = page.getByRole('button', { name: 'Search', exact: true });
    const before = (await search.boundingBox())!.x;
    await page.getByRole('button', { name: /^Linh Tran/ }).click();
    await expect(page.getByRole('menu')).toBeVisible();
    expect((await search.boundingBox())!.x, 'while the menu is open').toBe(before);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toBeHidden();
    expect((await search.boundingBox())!.x, 'after it closes').toBe(before);
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

    test('the sub-navigation and the badges', async ({ page }) => {
        await signIn(page, 'admin');
        // Narrower than the post's pages, which fit a wider phone.
        await page.setViewportSize({ width: 320, height: 844 });
        await page.goto('/admin/forge/posts/58');
        const pages = page.getByRole('navigation', { name: 'Pages' });
        // Once the fade's transition ends.
        await expect
            .poll(
                () =>
                    pages.evaluate((nav) => {
                        const edges = nav.querySelector('[data-scrolled-end]');
                        return edges ? getComputedStyle(edges, '::after').opacity : null;
                    }),
                { message: 'the row fades where its links scroll on' },
            )
            .toBe('1');

        await page.getByRole('button', { name: 'Toggle sidebar' }).click();
        const item = page.getByRole('dialog').getByRole('link', { name: /^Comments/ });
        // The navigation's badges arrive after the page, in a reload of their own.
        await expect
            .poll(() => item.evaluate((link) => !!link.parentElement!.querySelector('[data-sidebar="menu-badge"]')))
            .toBe(true);
        const [row, count] = await item.evaluate((link) =>
            [link, link.parentElement!.querySelector('[data-sidebar="menu-badge"]')!]
                .map((element) => element.getBoundingClientRect())
                .map(({ y, height }) => ({ y, height })),
        );
        expect(
            Math.abs(row.y + row.height / 2 - (count.y + count.height / 2)),
            'the badge sits in the middle',
        ).toBeLessThan(1.5);
    });
});

test('the shell, avatars, banner and action bar', async ({ page, renderer }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await signIn(page, 'admin');
    await openDashboard(page);
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    const width = (await sidebar.boundingBox())!.width;
    const first = (await sidebar.getByRole('link', { name: 'Dashboard' }).boundingBox())!.y;
    await page.route(new RegExp(`/vendor/halogen-${renderer}/app\\.js`), () => {});
    await page.goto('/admin/forge/posts', { waitUntil: 'commit' });
    const shell = page.locator('[data-halogen-shell="app"]');
    await expect(shell).toBeVisible();
    const shellSidebar = shell.getByText('Dashboard', { exact: true });
    // The browser paints the shell once its stylesheets load, which a read of its layout doesn't wait for.
    await expect
        .poll(() => shell.evaluate((element) => element.firstElementChild!.getBoundingClientRect().width), {
            message: 'the same width',
        })
        .toBe(width);
    await expect
        .poll(async () => Math.abs((await shellSidebar.boundingBox())!.y - first), {
            message: "the dashboard's item at its place",
        })
        .toBeLessThan(0.5);
    await page.unroute(new RegExp(`/vendor/halogen-${renderer}/app\\.js`));

    await page.goto('/admin/forge/venues/1/edit');
    // The avatar is decorative, so Linh Tran's initials find it, and their parent is its root.
    const avatar = page.getByRole('button', { name: /^Linh Tran/ }).getByText('LT', { exact: true });
    expect(await avatar.evaluate((initials) => getComputedStyle(initials.parentElement!, '::after').borderRadius)).toBe(
        await avatar.evaluate((initials) => getComputedStyle(initials.parentElement!).borderRadius),
    );
    const tone = await page
        .getByRole('button', { name: 'Save changes' })
        .evaluate((button) => getComputedStyle(button.parentElement!).backgroundColor);
    expect(tone, 'the bar keeps the page colour’s hue').not.toMatch(/oklch\([^)]*none/);
});

test("a render hook's element paints with its page", async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    // Whether the page's heading ever showed without the notice under it, from a hard load on.
    await page.addInitScript(() => {
        const seen = { alone: false };
        (window as unknown as { e2eHeading: typeof seen }).e2eHeading = seen;
        new MutationObserver(() => {
            if (document.querySelector('[data-halogen-page-header] h1') && !document.querySelector('redirects-notice'))
                seen.alone = true;
        }).observe(document, { childList: true, subtree: true });
    });
    await page.goto('/admin/forge/posts/1/edit');
    await expect(redirectsNotice(page)).toBeVisible();
    expect(
        await page.evaluate(() => (window as unknown as { e2eHeading: { alone: boolean } }).e2eHeading.alone),
        'the heading never shows before the notice under it',
    ).toBe(false);
});

test('error pages lead home by name', async ({ page, browser, errors }) => {
    // The missing pages answer 404, which the browser logs.
    errors.allow(/status of 404/);
    await signIn(page, 'admin');
    await page.goto('/admin/nope');
    await expect(page.getByRole('link', { name: /^Go to / }), 'a way back in a new tab').toBeVisible();

    // In a context of its own: the admin's page still asks for its channels, whose answers would replace the session.
    const context = await browser.newContext();
    const contributor = await context.newPage();
    await signIn(contributor, 'contributor');
    await contributor.goto('/write/forge/nope');
    await expect(contributor.getByRole('link', { name: /^(Go to|Về) / })).not.toHaveText(
        /dashboard|bảng điều khiển/i,
    );
    await context.close();
});
