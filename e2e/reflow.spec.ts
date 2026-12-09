// The panel's layout at every width (D45): every page of The Forge, at 390 and 768 px with touch and at 1024, 1280,
// 1440 and 1920 px with a mouse, in light and dark mode, is no wider than the window, so only a table's own box scrolls
// sideways; keeps the top bar's controls on screen; lays no interactive element over another; clips no text inside its
// box but where it ends in an ellipsis or a clamp; gives every control a target of 44 px on touch and 24 px with a
// mouse; and starts the inputs of one form row level. It walks the dashboard, every list, a record's create, edit and
// View pages, the schema and custom pages, a cluster's members and the profile, as the admin, who sees them all. Beside
// the walk: the sidebar opens over the page below 1024 px (lg); on a phone, the top bar sticks as the page scrolls, "Back to
// Posts" stands for the breadcrumbs, and an issue's header tools stay in one row while they fit; the Calendar holds a
// phone's width with its month, its links and its days (B17); and the comment queue's status and time sit level with
// each comment (U19). It changes nothing.
import type { Browser, Locator, Page } from '@playwright/test';

import { cards, expect, logIn, records, smallTargets, test } from './support';

/** The widths of the walk, the phone's and the tablet's with touch. */
const WIDTHS = [
    { width: 390, touch: true },
    { width: 768, touch: true },
    { width: 1024, touch: false },
    { width: 1280, touch: false },
    { width: 1440, touch: false },
    { width: 1920, touch: false },
];
/** Reports every page and width that breaks, rather than the first. */
const soft = expect.configure({ soft: true, timeout: 2_000 });

type Shared = {
    panel: {
        navigation: { items: { url: string }[] }[];
        userMenu?: { groups?: { url?: string }[][] };
    };
};

/** The panel's own pages that the first page links to: the sidebar's items and the user menu's links. */
async function panelPages(page: Page): Promise<string[]> {
    const { panel } = await page.evaluate(
        () => JSON.parse(document.querySelector('script[data-page]')!.textContent!).props as Shared,
    );
    const urls = [
        ...panel.navigation.flatMap((group) => group.items.map((item) => item.url)),
        ...(panel.userMenu?.groups ?? []).flat().flatMap((item) => (item.url ? [item.url] : [])),
    ];
    return [...new Set(urls.map((url) => new URL(url, page.url())))]
        .filter((url) => url.origin === new URL(page.url()).origin && url.pathname.startsWith('/admin'))
        .map((url) => url.pathname + url.search);
}

/**
 * The pages of a list's first record and its create page, which the list links to: the record's edit page, and its
 * View page where the list links to one, as it does unless the resource goes without.
 */
async function recordPages(page: Page, list: string): Promise<string[]> {
    const base = new URL(list, page.url()).pathname;
    const hrefs = (
        await page
            .getByRole('main')
            .getByRole('link')
            .evaluateAll((links) =>
                links.map((link) =>
                    link instanceof HTMLAnchorElement && link.origin === location.origin ? link.pathname : '',
                ),
            )
    ).filter((href) => href.startsWith(`${base}/`));
    const create = hrefs.filter((href) => href === `${base}/create`);
    const record = hrefs.find((href) => href !== `${base}/create` && !href.slice(base.length + 1).includes('?'));
    if (!record) return create;
    const key = record.slice(base.length + 1).split('/')[0];
    const view = hrefs.includes(`${base}/${key}`) ? [`${base}/${key}`] : [];
    return [...create, ...view, `${base}/${key}/edit`];
}

/** The pages of the cluster whose member the page is, which its sub-navigation links to. */
async function clusterPages(page: Page): Promise<string[]> {
    return page
        .getByRole('main')
        .getByRole('navigation', { name: 'Pages' })
        .getByRole('link')
        .evaluateAll((links) =>
            links.flatMap((link) =>
                link instanceof HTMLAnchorElement && link.origin === location.origin ? [link.pathname] : [],
            ),
        );
}

/** Every page of the panel that the admin reaches from the sidebar, the user menu, the lists and the clusters. */
async function everyPage(page: Page): Promise<string[]> {
    await logIn(page);
    // The page's own data, which a visit after the login rewrites, holds the member's sidebar.
    await page.reload();
    const pages = ['/admin/forge', ...(await panelPages(page))];
    for (const list of [...pages]) {
        // The dashboard's links lead to the lists, not to records of its own.
        if (list === '/admin/forge') continue;
        await page.goto(list);
        await page.waitForLoadState('networkidle');
        // A cluster's item leads to its first member, whose sub-navigation lists the others.
        const at = new URL(page.url()).pathname;
        for (const found of [...(await recordPages(page, at)), ...(await clusterPages(page))]) {
            if (!pages.includes(found)) pages.push(found);
        }
    }
    return pages;
}

/**
 * What breaks the page's layout at the current width, as a list of findings that is empty when nothing does:
 * - the page wider than the window, and the top bar's controls that end past it;
 * - two interactive elements that overlap, apart from what sticks or floats over the page by design;
 * - text that a box clips, unless the box ends it in an ellipsis or a clamp, or scrolls;
 * - the inputs of one row of a form's grid that start at different heights.
 * An element's box is cut to the boxes of the ancestors that clip it, so that what a table scrolls out of view takes
 * no room.
 */
function layout(page: Page) {
    return page.evaluate(() => {
        const findings: string[] = [];
        const name = (element: Element) =>
            `${element.getAttribute('role') ?? element.tagName.toLowerCase()} "${(
                element.getAttribute('aria-label') ||
                element.textContent ||
                element.getAttribute('name') ||
                ''
            )
                .trim()
                .slice(0, 40)}"`;
        const shown = (element: Element) =>
            element.checkVisibility({ opacityProperty: true, visibilityProperty: true }) &&
            !element.closest('[aria-hidden="true"], [inert]');
        const clips = (style: CSSStyleDeclaration) =>
            ['hidden', 'clip', 'auto', 'scroll'].includes(style.overflowX) ||
            ['hidden', 'clip', 'auto', 'scroll'].includes(style.overflowY);
        /** The part of `element`'s box that its clipping ancestors leave in view, or null when none of it is. */
        const visibleBox = (element: Element) => {
            let { left, top, right, bottom } = element.getBoundingClientRect();
            for (let node = element.parentElement; node && node !== document.body; node = node.parentElement) {
                if (!clips(getComputedStyle(node))) continue;
                const box = node.getBoundingClientRect();
                left = Math.max(left, box.left);
                top = Math.max(top, box.top);
                right = Math.min(right, box.right);
                bottom = Math.min(bottom, box.bottom);
            }
            return right - left > 1 && bottom - top > 1 ? { left, top, right, bottom } : null;
        };
        /** Whether `element` or an ancestor sticks or floats over the page, as a top bar or an action bar does. */
        const floats = (element: Element) => {
            for (let node: Element | null = element; node; node = node.parentElement) {
                const { position } = getComputedStyle(node);
                if (position === 'sticky' || position === 'fixed') return true;
            }
            return false;
        };
        /** Whether `element` is visually hidden, inside a box of a pixel or less, as text for screen readers is. */
        const visuallyHidden = (element: Element) => {
            for (let node: Element | null = element; node; node = node.parentElement) {
                const box = node.getBoundingClientRect();
                if (box.width <= 1 || box.height <= 1) return true;
            }
            return false;
        };

        const root = document.scrollingElement!;
        if (root.scrollWidth > root.clientWidth) findings.push(`the page is ${root.scrollWidth - root.clientWidth}px wider than the window`);
        for (const control of document.querySelectorAll('header button, header a')) {
            if (shown(control) && control.getBoundingClientRect().right > window.innerWidth + 0.5) {
                findings.push(`${name(control)} ends past the window`);
            }
        }

        const interactive = [
            ...document.querySelectorAll(
                'a[href], button, input:not([type="hidden"]), select, textarea, [role="button"], [role="link"], [role="checkbox"], [role="radio"], [role="switch"], [role="tab"], [role="combobox"], [role="slider"]',
            ),
        ].flatMap((element) => {
            if (!shown(element) || floats(element)) return [];
            const box = visibleBox(element);
            return box ? [{ element, box }] : [];
        });
        for (let i = 0; i < interactive.length; i++) {
            for (let j = i + 1; j < interactive.length; j++) {
                const a = interactive[i];
                const b = interactive[j];
                if (a.element.contains(b.element) || b.element.contains(a.element)) continue;
                // A control drawn inside another's box, as a date field's calendar button sits in its input, is
                // placed there; two that overlap only in part cover each other.
                const inside = (inner: typeof a.box, outer: typeof a.box) =>
                    inner.left >= outer.left - 0.5 &&
                    inner.right <= outer.right + 0.5 &&
                    inner.top >= outer.top - 0.5 &&
                    inner.bottom <= outer.bottom + 0.5;
                if (inside(a.box, b.box) || inside(b.box, a.box)) continue;
                const width = Math.min(a.box.right, b.box.right) - Math.max(a.box.left, b.box.left);
                const height = Math.min(a.box.bottom, b.box.bottom) - Math.max(a.box.top, b.box.top);
                if (width > 1 && height > 1) findings.push(`${name(a.element)} overlaps ${name(b.element)}`);
            }
        }

        const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
        const seen = new Set<Element>();
        for (let text = walker.nextNode(); text; text = walker.nextNode()) {
            const parent = text.parentElement;
            if (!parent || seen.has(parent) || !text.textContent?.trim()) continue;
            seen.add(parent);
            if (parent.closest('svg, script, style, template') || !shown(parent) || visuallyHidden(parent)) continue;
            const range = document.createRange();
            range.selectNodeContents(text);
            const span = range.getBoundingClientRect();
            if (span.width === 0 || span.height === 0) continue;
            let x = true;
            let y = true;
            for (let node: Element | null = parent; node && node !== document.body && (x || y); node = node.parentElement) {
                const style = getComputedStyle(node);
                // A box that ends its text in an ellipsis or a clamp shows that it cuts it short.
                if (style.textOverflow === 'ellipsis') x = false;
                if (style.webkitLineClamp !== 'none') y = false;
                const box = node.getBoundingClientRect();
                if (x && ['hidden', 'clip'].includes(style.overflowX) && (span.right > box.right + 1 || span.left < box.left - 1)) {
                    findings.push(`"${text.textContent.trim().slice(0, 40)}" is cut at the side of ${name(node)}`);
                    break;
                }
                if (y && ['hidden', 'clip'].includes(style.overflowY) && (span.bottom > box.bottom + 1 || span.top < box.top - 1)) {
                    findings.push(`"${text.textContent.trim().slice(0, 40)}" is cut at the foot of ${name(node)}`);
                    break;
                }
                // What a box scrolls out of view isn't clipped.
                if (['auto', 'scroll'].includes(style.overflowX)) x = false;
                if (['auto', 'scroll'].includes(style.overflowY)) y = false;
            }
        }

        /** The top of `control`'s frame: the input group or the segments' group that draws its boundary. */
        const frameTop = (control: Element) => {
            for (let node = control.parentElement, depth = 0; node && depth < 2; node = node.parentElement, depth++) {
                if (node.matches('[role="group"]') && Number.parseFloat(getComputedStyle(node).borderTopWidth) > 0) {
                    return node.getBoundingClientRect().top;
                }
            }
            return control.getBoundingClientRect().top;
        };
        const INPUTS =
            'input:not([type="hidden"], [type="checkbox"], [type="radio"], [type="file"]), textarea, [role="combobox"], [role="spinbutton"]';
        for (const grid of document.querySelectorAll('form *, [role="dialog"] *')) {
            if (!['grid', 'inline-grid'].includes(getComputedStyle(grid).display)) continue;
            const rows = new Map<number, number[]>();
            for (const item of grid.children) {
                if (!shown(item)) continue;
                const input = [...item.querySelectorAll(INPUTS)].find((control) => shown(control) && !visuallyHidden(control));
                if (!input) continue;
                const top = Math.round(item.getBoundingClientRect().top);
                rows.set(top, [...(rows.get(top) ?? []), frameTop(input)]);
            }
            for (const tops of rows.values()) {
                if (tops.length > 1 && Math.max(...tops) - Math.min(...tops) > 1) {
                    findings.push(`the inputs of a row of ${name(grid.closest('form, [role="dialog"]')!)} start ${Math.round(Math.max(...tops) - Math.min(...tops))}px apart`);
                }
            }
        }
        return findings;
    });
}

/** Opens a context at the first of `widths`, with touch as they have it, in `colorScheme`, logged in as the admin. */
async function at(browser: Browser, widths: typeof WIDTHS, colorScheme: 'light' | 'dark') {
    const touch = widths[0].touch;
    const context = await browser.newContext({
        viewport: { width: widths[0].width, height: 900 },
        isMobile: touch,
        hasTouch: touch,
        colorScheme,
    });
    const page = await context.newPage();
    await logIn(page);
    return page;
}

test('every page holds every width', async ({ browser, page }) => {
    test.setTimeout(1_800_000);
    const pages = await everyPage(page);
    expect(pages, 'every list, form and page of the panel').toEqual(
        expect.arrayContaining(['/admin/forge/posts', '/admin/forge/posts/create', '/admin/forge/meetups', '/admin/forge/website/settings']),
    );

    for (const [touch, colorScheme] of [
        [true, 'light'],
        [false, 'light'],
        [true, 'dark'],
        [false, 'dark'],
    ] as const) {
        const widths = WIDTHS.filter((width) => width.touch === touch);
        const walker = await at(browser, widths, colorScheme);
        for (const url of pages) {
            await walker.setViewportSize({ width: widths[0].width, height: 900 });
            const response = await walker.goto(url);
            expect(response?.status(), url).toBe(200);
            await walker.waitForLoadState('networkidle');
            for (const { width } of widths) {
                await walker.setViewportSize({ width, height: 900 });
                await soft.poll(() => layout(walker), { message: `${url} at ${width}px, ${colorScheme}` }).toEqual([]);
                await soft
                    .poll(() => smallTargets(walker, touch ? 44 : 24), {
                        message: `every control of ${url} at ${width}px, ${colorScheme}, is a ${touch ? 44 : 24} px target`,
                    })
                    .toEqual([]);
            }
        }
        await walker.context().close();
    }
});

test('the sidebar opens over the page below 1024 px, the default lg breakpoint', async ({ page }) => {
    await logIn(page);
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle Sidebar' });

    await page.setViewportSize({ width: 1024, height: 900 });
    await expect(sidebar.getByRole('navigation', { name: 'Navigation' }), 'docked from lg up').toBeVisible();

    await page.setViewportSize({ width: 1023, height: 900 });
    await expect(sidebar, 'off-canvas below lg, so a portrait tablet keeps its width for the page').toHaveCount(0);
    await toggle.click();
    await expect(page.getByRole('dialog').getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toHaveCount(0);
});

test("the top bar stays on screen and an issue's tools fit a phone", async ({ page }) => {
    await logIn(page);
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/forge/posts');
    // A phone shows the posts as cards.
    const post = await cards(page, 'Posts')
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    await page.goto(new URL(post!, page.url()).pathname);

    // Below `sm` a link back to the list stands for the breadcrumbs.
    const back = page.getByRole('link', { name: 'Back to Posts' });
    const breadcrumbs = page.getByRole('navigation', { name: 'Breadcrumb' });
    await expect(back).toBeVisible();
    await expect(breadcrumbs).toBeHidden();

    // The top bar's toggle stays where it is as the page scrolls under the bar.
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle Sidebar' });
    const top = (await toggle.boundingBox())!.y;
    await page.mouse.wheel(0, 2000);
    await expect
        .poll(async () => (await toggle.boundingBox())!.y, {
            message: 'the top bar sticks to the top as the page scrolls',
        })
        .toBe(top);

    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(breadcrumbs).toBeVisible();
    await expect(back).toBeHidden();

    // The draft issue's three tools, the seed's last issue, fit a phone's header, so none folds into a menu: the
    // header folds its tools by the room they take, not by their number.
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/forge/issues/6');
    const actions = page.getByRole('main');
    const tools = [
        actions.getByRole('button', { name: 'Send test' }),
        actions.getByRole('button', { name: 'Send', exact: true }),
        actions.getByRole('link', { name: 'Edit' }),
    ];
    for (const tool of tools) await expect(tool).toBeInViewport({ ratio: 1 });
    const tops = await Promise.all(tools.map(async (tool) => (await tool.boundingBox())!.y));
    expect(new Set(tops).size, 'the tools share one row').toBe(1);
    await expect(actions.getByRole('button', { name: 'More' })).toHaveCount(0);
});

test("the Calendar holds a phone's width with its month, its links and its days", { tag: '@react' }, async ({
    browser,
}) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await logIn(page);
    await page.goto('/admin/forge/calendar');
    const month = new Date().toLocaleString('en-US', { month: 'long', year: 'numeric', timeZone: 'UTC' });
    const main = page.getByRole('main');
    const heading = main.getByRole('heading', { name: month, level: 2 });
    const months = main.getByRole('navigation', { name: 'Months' });
    const days = main.getByRole('list', { name: `Posts and meetups in ${month}` });
    for (const [part, what] of [
        [heading, 'the month heads the page'],
        [months.getByRole('link').first(), 'the month before is a tap away'],
        [months.getByRole('link').last(), 'and the month after'],
        [days.getByText('Meetup', { exact: true }).first(), "the month's meetups are listed by day"],
    ] as const) {
        await expect(part, what).toBeInViewport({ ratio: 1 });
    }
    await expect(main.getByRole('table', { name: `Posts and meetups in ${month}` }), 'with no grid').toBeHidden();
    expect(await layout(page), 'and nothing breaks out of the page').toEqual([]);
    await context.close();
});

test("the comment queue's status and time sit level with each comment", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await logIn(page, 'moderator@example.com');
    await page.goto('/admin/forge/comments');
    await page.waitForLoadState('networkidle');
    const row = records(page.getByRole('table', { name: 'Comments', exact: true })).first();
    const middle = async (part: Locator) => {
        const box = (await part.boundingBox())!;
        return box.y + box.height / 2;
    };
    const level = await middle(row);
    const status = await middle(row.getByRole('combobox'));
    const received = await middle(row.getByRole('cell').last().getByRole('button'));
    expect(Math.abs(status - level), "the status's select sits in the middle of the comment's row").toBeLessThan(1);
    expect(Math.abs(received - level), 'and so does the time it arrived').toBeLessThan(1);
});
