// The shell's sticky layers and loading, which jsdom can't lay out: a control that Tab or Shift+Tab focuses never sits
// under the top bar, a table's header, the form's section links or the action bar (WCAG 2.4.11), and the rich editor's
// toolbar sticks under the section links; the page, its bars and its sheets stay clear of a phone's notch and home
// indicator; the user menu leaves the top bar's actions where they were, in WebKit too;
// the loading shell's sidebar is the app's, and the Headline notice plugin's banner paints with the post's edit page
// rather than pushing it down; an error page leads a logged-in user home by its name; and a table's header stays above the rows
// that scroll under it, its pinned cells above the cells that scroll beside them, every cell of it opaque. It changes no
// data.
import type { Locator, Page } from '@playwright/test';

import { expect, headlineNotice, openDashboard, signIn, test } from './support';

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

/** Scrolls `control` under what sticks at the window's `edge`, and gives it the focus, which scrolls it clear. */
async function focusUnder(page: Page, control: Locator, edge: 'top' | 'bottom') {
    await control.evaluate((element: HTMLElement, at) => {
        const box = element.getBoundingClientRect();
        window.scrollBy({ top: at === 'top' ? box.top : box.bottom - window.innerHeight, behavior: 'instant' });
        element.focus({ preventScroll: true });
    }, edge);
    expect(await hiddenFocus(page), `a bar covers the control at the window's ${edge}`).toBeGreaterThan(0);
    await control.blur();
    await control.focus();
    await expect
        .poll(() => hiddenFocus(page), `the focused control shows whole at the window's ${edge}`)
        .toBe(0);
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
    const before = await page.evaluate(() => window.scrollY);
    await page.mouse.wheel(0, 600);
    // The wheel's scroll starts and goes on after the call.
    await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(before);
    await expect(async () => {
        const [nav, bar] = [await links.boundingBox(), await toolbar.boundingBox()];
        expect(bar!.y, "the editor's toolbar sticks under the section links").toBeGreaterThanOrEqual(
            nav!.y + nav!.height - 1,
        );
    }).toPass({ timeout: 5000 });

    const title = page.getByLabel('Title', { exact: true });
    await focusUnder(page, title, 'top');
    await focusUnder(page, page.getByRole('combobox', { name: 'Category', exact: true }), 'bottom');
    await title.focus();
    await walk(page, 40);
    await walk(page, 40, 'Shift+Tab');
});

// A phone's notch and home indicator, which only Chromium's protocol can give a window.
test('the page, its bars and its sheets stay clear of a notch and the home indicator', async ({ page }) => {
    const [NOTCH, SIDE, HOME] = [47, 44, 34];
    const phone = { width: 390, height: 844 };
    const protocol = await page.context().newCDPSession(page);
    const inset = (insets: { top?: number; right?: number; bottom?: number; left?: number }) =>
        protocol.send('Emulation.setSafeAreaInsetsOverride', { insets });
    const above = async (control: Locator, what: string) => {
        await control.waitFor();
        // A sheet slides in from under the window.
        await expect
            .poll(async () => {
                const box = (await control.boundingBox())!;
                return box.y + box.height;
            }, `${what} ends above the home indicator`)
            .toBeLessThanOrEqual(phone.height - HOME);
    };

    await page.setViewportSize(phone);
    await signIn(page, 'admin');
    await inset({ top: NOTCH, bottom: HOME });
    await page.goto('/admin/forge/posts');
    const create = page.getByRole('group', { name: 'Page actions' }).getByRole('link', { name: 'New post', exact: true });
    await above(create, "the list's main action");
    await page.getByRole('button', { name: /^Filters/ }).click();
    const filters = page.getByRole('dialog', { name: 'Filters' });
    await above(filters.getByRole('button', { name: /^Apply/ }), "the filters' Apply");
    await filters.getByRole('button', { name: 'Close' }).click();
    await expect(filters).toBeHidden();
    await page.getByRole('main').getByRole('button', { name: 'Search', exact: true }).first().click();
    const search = page.getByRole('dialog', { name: 'Command palette' }).getByRole('combobox');
    await search.waitFor();
    await expect
        .poll(async () => (await search.boundingBox())!.y, "the palette's search starts under the notch")
        .toBeGreaterThanOrEqual(NOTCH);
    await page.getByRole('option', { name: 'Ask the assistant' }).click();
    const assistant = page.getByRole('dialog', { name: 'Assistant' });
    await above(assistant.getByRole('textbox').last(), "the assistant's question");

    await page.goto('/admin/forge/posts/58/edit');
    await above(page.getByRole('button', { name: 'Save changes' }), "the form's Save");

    // On its side, the notch is at one end of the window, and the corners are round at both.
    await page.setViewportSize({ width: phone.height, height: phone.width });
    await inset({ left: SIDE, right: SIDE });
    await page.goto('/admin/forge/posts');
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' });
    for (const start of [toggle, page.getByRole('heading', { level: 1 })]) {
        await expect
            .poll(async () => (await start.boundingBox())!.x, 'the page starts beside the notch')
            .toBeGreaterThanOrEqual(SIDE);
    }
    const end = (await create.boundingBox())!;
    expect(end.x + end.width, 'the page ends before the other side').toBeLessThanOrEqual(phone.height - SIDE);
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
    expect((await search.boundingBox())!.x, 'while the menu is open').toBeCloseTo(before, 0);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toBeHidden();
    expect((await search.boundingBox())!.x, 'after it closes').toBeCloseTo(before, 0);
});

test("the loading shell's sidebar is the app's", async ({ page, renderer }) => {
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
        .poll(async () => {
            const shown = await shell.evaluate((element) => element.firstElementChild!.getBoundingClientRect().width);
            return Math.abs(shown - width);
        }, 'the same width')
        .toBeLessThan(4);
    await expect
        .poll(async () => Math.abs((await shellSidebar.boundingBox())!.y - first), {
            message: "the dashboard's item at its place",
        })
        .toBeLessThan(4);
    await page.unroute(new RegExp(`/vendor/halogen-${renderer}/app\\.js`));
});

test("a render hook's element paints with its page", async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    // Whether the page's heading ever showed without the notice under it, from a hard load on.
    await page.addInitScript(() => {
        const seen = { alone: false };
        (window as unknown as { e2eHeading: typeof seen }).e2eHeading = seen;
        new MutationObserver(() => {
            if (document.querySelector('[data-halogen-page-header] h1') && !document.querySelector('headline-notice'))
                seen.alone = true;
        }).observe(document, { childList: true, subtree: true });
    });
    await page.goto('/admin/forge/posts/1/edit');
    await expect(headlineNotice(page)).toBeVisible();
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
