// The panel's layout at every width (D45), in light mode, since the scheme changes colours alone: a test for each page
// of The Forge that the admin reaches, and for each that the editor reaches in Vietnamese, whose labels run longer, at
// 320, 390 and 768 px with touch and at 1024, 1280, 1440 and 1920 px with a mouse. WCAG's reflow asks for 320 px, which
// is also a 1280 px window at 400%. Beside them: the sidebar, the phone's top bar, a list's controls at 320 px, the
// meetups' calendar and a field in two languages on a phone, the comment queue's row (U19), a fieldset's legend, a
// row's main action, and the panel's details at 1440 px in both densities and at 390 px with touch. It changes nothing.
import type { Browser, Locator, Page } from '@playwright/test';

import {
    cards,
    compactDensity,
    expect,
    nextMeetup,
    openDashboard,
    records,
    type Role,
    SELECT_RECORD,
    sessionFile,
    signIn,
    test,
} from './support';
import { forge } from './forge';

/** Shards share this file's tests out, where they would otherwise take a file whole. */
test.describe.configure({ mode: 'parallel' });

/**
 * The widths that a page is held to, with touch and with a mouse. A tablet turns back into a phone, since a page moves
 * its actions between its heading and a bar as it turns.
 */
const WIDTHS = [
    { touch: true, widths: [320, 390, 768, 320] },
    { touch: false, widths: [1024, 1280, 1440, 1920] },
];

/** The dashboard, whose address every page of the panel starts with. */
const DASHBOARD = '/admin/forge';
/** Every page of the panel, by who reads it. `{record}` is the first record that the page's list links to. */
const SHARED = [
    ...['', '/audience', '/website', '/profile', '/staff'],
    ...['/posts', '/posts/create', '/posts/{record}/edit'],
    ...['/archived-posts', '/archived-posts/{record}/edit'],
    ...['/comments', '/comments/create'],
    ...['/media', '/media/{record}/edit'],
    ...['/meetups', '/meetups/create', '/meetups/{record}/edit'],
    ...['/venues', '/venues/create', '/venues/{record}/edit'],
    ...['/subscribers', '/subscribers/create', '/subscribers/{record}/edit'],
    ...['/issues', '/issues/create', '/issues/{record}/edit'],
    ...['/screens', '/screens/{record}'],
    ...['/topics', '/media-library', '/operations'],
];
const has = (page: string) => !forge.missingPages.includes(page);
const PAGES = {
    admin: [
        ...SHARED,
        ...['/staff/create', '/staff/{record}/edit', '/staff/lenses/top-writers', '/activity'],
        ...['/website/settings', '/website/redirects', '/website/check-link'],
        ...['/backups', '/health', '/roles', '/roles/create', '/roles/{record}/edit'],
        ...['queues', 'failed-jobs', 'batches', 'workflow-runs', 'schedule'].map((page) => `/operations/${page}`),
    ].filter(has),
    editor: [...SHARED, '/staff/{record}'].filter(has),
};
/** Reports every page and width that breaks, rather than the first. */
const soft = expect.configure({ soft: true, timeout: 2_000 });

/** A page as `PAGES` names it, and its address. */
type Found = { page: string; url: string };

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

/** The paths under `list`, the list that `page` is on, which it links to. */
async function linksUnder(page: Page, list: string): Promise<string[]> {
    const hrefs = await page
        .getByRole('main')
        .getByRole('link')
        .evaluateAll((links) =>
            links.map((link) =>
                link instanceof HTMLAnchorElement && link.origin === location.origin ? link.pathname : '',
            ),
        );
    return hrefs.filter((href) => href.startsWith(`${list}/`)).map((href) => href.slice(list.length));
}

/** The key of the first record that the list links to. */
const firstRecord = (links: string[]) => links.find((link) => link !== '/create')?.split('/')[1];

/**
 * The pages of a list's first record and its create page, which the list links to: the record's edit page, and its
 * View page where the list links to one, as it does unless the resource goes without.
 */
async function recordPages(page: Page, list: string): Promise<Found[]> {
    const links = await linksUnder(page, list);
    const create = links.includes('/create') ? [{ page: `${list}/create`, url: `${list}/create` }] : [];
    const record = firstRecord(links);
    if (!record) return create;
    const view = links.includes(`/${record}`) ? [''] : [];
    return [
        ...create,
        ...[...view, '/edit'].map((end) => ({ page: `${list}/{record}${end}`, url: `${list}/${record}${end}` })),
    ];
}

/** The pages of the cluster whose member the page is, which its sub-navigation's tabs link to. */
async function clusterPages(page: Page): Promise<string[]> {
    return page
        .getByRole('main')
        .getByRole('navigation', { name: 'Pages' })
        .getByRole('tab')
        .evaluateAll((tabs) =>
            tabs.flatMap((tab) =>
                tab instanceof HTMLAnchorElement && tab.origin === location.origin ? [tab.pathname] : [],
            ),
        );
}

/** Every page that `role` reaches from the sidebar, the user menu, the lists and the clusters, as `PAGES` names them. */
async function everyPage(page: Page, role: Role): Promise<string[]> {
    await signIn(page, role);
    await openDashboard(page);
    // The page's own data, which a visit after the login rewrites, holds the member's sidebar.
    await page.reload();
    // WebKit gives the next page this address when it leaves while the widgets load.
    await page.waitForLoadState('networkidle');
    const menu = [...new Set([DASHBOARD, ...(await panelPages(page))])];
    const found = menu.map((url): Found => ({ page: url, url }));
    for (const list of menu) {
        // The dashboard's links lead to the lists, not to records of its own.
        if (list === DASHBOARD) continue;
        await page.goto(list);
        await page.waitForLoadState('networkidle');
        // A cluster's item leads to its first member, whose sub-navigation lists the others.
        const at = new URL(page.url()).pathname;
        const cluster = (await clusterPages(page)).map((url) => ({ page: url, url }));
        found.push(...(await recordPages(page, at)), ...cluster);
    }
    // A record's edit page is found by its key, which a member who may only view the record is refused.
    const reached = new Set<string>();
    for (const { page: name, url } of found) if ((await page.request.get(url)).ok()) reached.add(name);
    return [...reached];
}

// What breaks the page's layout at the current width, as findings that are empty when nothing does.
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
        /** The part of `element`'s `line` that its clipping ancestors leave in view, or null when none of it is. */
        const visibleBox = (element: Element, line: DOMRect) => {
            let { left, top, right, bottom } = line;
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
            // A link that wraps has a box for each line, and what floats beside one line is clear of the next.
            return [...element.getClientRects()].flatMap((line) => {
                const box = visibleBox(element, line);
                return box ? [{ element, box }] : [];
            });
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

        // A tab that its list squeezes below its label's width lets the label run over the next tab. The label is the
        // tab's elements and text but those for screen readers alone, such as a badge's tooltip, whose box of a pixel
        // shows none of the text that a range still measures past it.
        for (const tab of document.querySelectorAll('[role="tab"]')) {
            if (!shown(tab)) continue;
            const parts = [...tab.querySelectorAll('*')]
                .filter((element) => !visuallyHidden(element))
                .map((element) => element.getBoundingClientRect());
            const texts = document.createTreeWalker(tab, NodeFilter.SHOW_TEXT);
            for (let text = texts.nextNode(); text; text = texts.nextNode()) {
                if (!text.textContent?.trim() || visuallyHidden(text.parentElement!)) continue;
                const range = document.createRange();
                range.selectNodeContents(text);
                parts.push(range.getBoundingClientRect());
            }
            const box = tab.getBoundingClientRect();
            const spills = parts.some(
                (part) =>
                    part.left < box.left - 1 ||
                    part.right > box.right + 1 ||
                    part.top < box.top - 1 ||
                    part.bottom > box.bottom + 1,
            );
            if (spills) findings.push(`${name(tab)} doesn't hold its label`);
        }

        // A row centred in less room than it needs starts before the point that its scroll reaches.
        for (const row of document.querySelectorAll('[role="tablist"]')) {
            const start = row.querySelector('[role="tab"]')?.getBoundingClientRect().left ?? 0;
            if (shown(row) && row.scrollLeft === 0 && start < row.getBoundingClientRect().left - 1) {
                findings.push(`${name(row)} starts out of its scroll's reach`);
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

        // A segment doesn't clip, so a value wider than its box, as a 12-hour clock's PM, runs over the next one. WebKit adds
        // two pixels to the text for the caret.
        for (const segment of document.querySelectorAll('[role="spinbutton"][data-type]')) {
            if (shown(segment) && segment.scrollWidth > segment.clientWidth + 2) {
                findings.push(`${segment.ariaLabel} "${segment.ariaValueText}" runs out of its segment`);
            }
        }
        // An input keeps the width of its `size` whatever it holds, which spreads a time's segments apart.
        const context = document.createElement('canvas').getContext('2d')!;
        for (const segment of document.querySelectorAll(
            '[role="spinbutton"][data-type]',
        )) {
            if (!shown(segment)) continue;
            const text =
                segment instanceof HTMLInputElement ? segment.value || segment.placeholder : (segment.textContent ?? '');
            const style = getComputedStyle(segment);
            context.font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
            const px = (value: string) => Number.parseFloat(value) || 0;
            const fits =
                context.measureText(text).width +
                px(style.paddingLeft) +
                px(style.paddingRight) +
                px(style.borderLeftWidth) +
                px(style.borderRightWidth);
            const width = segment.getBoundingClientRect().width;
            if (width > Math.max(px(style.minWidth), fits) + 2) {
                findings.push(`"${text}" sits in a segment ${Math.round(width - fits)}px wider than it`);
            }
        }

        // A field takes the width of the box it sits in; a fieldset is as wide as its content unless told otherwise, so
        // a repeater's item that doesn't shrink widens it past its column.
        for (const field of document.querySelectorAll('form [data-slot="field-set"], form [data-slot="field"]')) {
            const parent = field.parentElement;
            if (!parent || !shown(field) || visuallyHidden(field)) continue;
            const [own, box] = [field.getBoundingClientRect(), parent.getBoundingClientRect()];
            if (own.right > box.right + 1 || own.left < box.left - 1) {
                findings.push(`${name(field)} is ${Math.round(own.width - box.width)}px wider than its column`);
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

/** The address of `path`, one of `PAGES`, whose record the list that it is under links to first. */
async function addressOf(page: Page, path: string): Promise<string> {
    const [list, isOfRecord] = [DASHBOARD + path.split('/{record}')[0], path.includes('{record}')];
    if (!isOfRecord) return list;
    await page.goto(list);
    await page.waitForLoadState('networkidle');
    const record = firstRecord(await linksUnder(page, list));
    expect(record, `${list} links to a record`).toBeTruthy();
    return DASHBOARD + path.replace('{record}', record!);
}

// Minh Nguyen, the seeded editor, works in Vietnamese, whose labels run longer than English ones: no text clips, the
// record's tabs scroll rather than clip, and every badge and toast holds.
for (const role of ['admin', 'editor'] as const) {
    test(`PAGES names every page that the ${role} reaches`, async ({ page }) => {
        const named = PAGES[role].map((path) => DASHBOARD + path);
        expect((await everyPage(page, role)).sort()).toEqual(named.sort());
    });

    for (const path of PAGES[role]) {
        test(`${DASHBOARD}${path} holds every width for the ${role}`, async ({ browser, page }) => {
            await signIn(page, role);
            const url = await addressOf(page, path);
            for (const { touch, widths } of WIDTHS) {
                const context = await browser.newContext({
                    viewport: { width: widths[0], height: 900 },
                    isMobile: touch,
                    hasTouch: touch,
                    storageState: sessionFile(role),
                });
                const walker = await context.newPage();
                const response = await walker.goto(url);
                expect(response?.status(), url).toBe(200);
                await walker.waitForLoadState('networkidle');
                for (const width of widths) {
                    await walker.setViewportSize({ width, height: 900 });
                    await soft.poll(() => layout(walker), { message: `${url} at ${width}px` }).toEqual([]);
                }
                await context.close();
            }
        });
    }
}

test('the sidebar opens over the page below 1024 px, the default lg breakpoint', async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' });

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
    await signIn(page, 'admin');
    await openDashboard(page);
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/forge/posts');
    // A phone shows the posts as cards.
    const post = await cards(page, 'Posts')
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    await page.goto(new URL(post!, page.url()).pathname);

    // Below `sm` a link back up one level, to the post above its edit page, stands for the breadcrumbs.
    const back = page.getByRole('main').getByRole('link', { name: /^Back to (?!Posts$)/ });
    const breadcrumbs = page.getByRole('navigation', { name: 'Breadcrumb' });
    await expect(back).toBeVisible();
    await expect(breadcrumbs).toBeHidden();

    // The top bar's toggle stays where it is as the page scrolls under the bar.
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' });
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

    // A phone folds the tools of the draft issue, the seed's last one, into one menu, so its title keeps the row.
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/forge/issues/6');
    await page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' }).click();
    for (const name of ['Send test', 'Send']) {
        await expect(page.getByRole('menuitem', { name, exact: true })).toBeInViewport({ ratio: 1 });
    }
    await page.keyboard.press('Escape');
    const edit = page.getByRole('group', { name: 'Page actions' }).getByRole('link', { name: 'Edit', exact: true });
    await expect(edit, 'the main action stays beside the menu').toBeInViewport({ ratio: 1 });
});

test("an issue's preheader in two languages holds a phone's width, one under the other", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 320, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    await page.goto('/admin/forge/issues/6/edit');
    await page.getByRole('button', { name: 'Show two languages', exact: true }).click();
    const [english, vietnamese] = ['English', 'Vietnamese'].map((language) =>
        page.getByLabel(`Preheader (${language})`, { exact: true }),
    );
    for (const width of [320, 390]) {
        await page.setViewportSize({ width, height: 844 });
        await soft.poll(() => layout(page), { message: `both languages at ${width}px` }).toEqual([]);
        const [above, below] = [(await english.boundingBox())!, (await vietnamese.boundingBox())!];
        soft(below.x, `they share an edge at ${width}px`).toBe(above.x);
        soft(below.y, `the second is under the first at ${width}px`).toBeGreaterThan(above.y + above.height);
    }
    await context.close();
});

test("the meetups' calendar holds a phone's width with its month and its views", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    // A phone opens on the agenda, which has the days with a meetup alone.
    await page.goto(`/admin/forge/meetups?layout=calendar&date=${nextMeetup()}`);
    const main = page.getByRole('main');
    await main.locator('[data-date]').first().waitFor();
    for (const [name, what] of [
        ['Previous', 'the month before is a tap away'],
        ['Next', 'and the month after'],
        ['Agenda', 'and the days as a list'],
    ] as const) {
        await expect(main.getByRole('button', { name, exact: true }), what).toBeInViewport({ ratio: 1 });
    }
    expect(await layout(page), 'and nothing breaks out of the page').toEqual([]);
    await context.close();
});

test("a phone's tab row opens with the selected tab in view after the visit that its last tab starts", async ({
    browser,
}) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    for (const [start, tab, end] of [
        ['/admin/forge/posts/1', 'SEO preview', '/admin/forge/posts/1/seo-preview'],
        ['/admin/forge/operations', 'Schedule', '/admin/forge/operations/schedule'],
    ]) {
        await page.goto(start);
        const row = page.getByRole('main').getByRole('navigation', { name: 'Pages' });
        await row.getByRole('tab', { name: tab }).tap();
        await page.waitForURL(end);
        await expect(row.getByRole('tab', { name: tab }), `${tab} shows in its row on ${end}`).toBeInViewport({ ratio: 0.99 });
    }
    await context.close();
});

test("a list's main action stays at the end of a phone's screen, and a record's actions fold into one menu", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    const create = page.getByRole('group', { name: 'Page actions' }).getByRole('link', { name: 'New post', exact: true });
    await expect(create).toBeInViewport({ ratio: 1 });
    const box = (await create.boundingBox())!;
    expect(box.height, "it is a finger's target").toBeGreaterThanOrEqual(44);
    expect(box.y, 'in reach of a thumb').toBeGreaterThan(844 - 100);
    await page.goto('/admin/forge/posts/1');
    const actions = page.getByRole('group', { name: 'Page actions' });
    await expect(actions.getByRole('link', { name: 'Edit', exact: true })).toHaveCount(0);
    await actions.getByRole('button', { name: 'More' }).tap();
    await expect(page.getByRole('menuitem', { name: 'Change author' })).toBeVisible();
    await context.close();
});

test("a phone's top bar names the page once its heading has scrolled away", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    const heading = page.getByRole('heading', { level: 1, name: 'Posts' });
    const name = page.locator('main > header').getByText('Posts', { exact: true });
    await expect(heading).toBeVisible();
    await expect(name).toHaveCount(0);
    // A page that is still settling may put its scroll back.
    await expect(async () => {
        await page.mouse.wheel(0, 600);
        await expect(name).toBeVisible({ timeout: 1000 });
    }).toPass();
    await expect(page.getByRole('heading', { level: 1 }), 'it is no second heading').toHaveCount(1);
    await page.evaluate(() => window.scrollTo(0, 0));
    await expect(name).toHaveCount(0);
});

test("a phone's top bar names the page above whole, and its controls and cards are easy to press", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    // The width and height around each element's middle in which a press reaches it.
    const targets = (elements: Locator) =>
        elements.evaluateAll((all) =>
            all
                .filter((element) => element.getBoundingClientRect().width > 1)
                .map((element) => {
                    element.scrollIntoView({ block: 'center' });
                    const box = element.getBoundingClientRect();
                    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
                    const reach = (dx: number, dy: number) => {
                        let step = 0;
                        while (step < 200 && element.contains(document.elementFromPoint(x + dx * step, y + dy * step)))
                            step++;
                        return step;
                    };
                    const across = reach(-1, 0) + reach(1, 0) - 1;
                    const down = reach(0, -1) + reach(0, 1) - 1;
                    return { name: element.textContent, side: Math.min(across, down) };
                }),
        );
    const bar = page.locator('main > header');

    await page.goto('/admin/forge/comments/create');
    const back = bar.getByRole('link', { name: 'Back to Comments' });
    const isWhole = (link: Locator) =>
        link.locator('.truncate').evaluate((title) => title.scrollWidth <= title.clientWidth);
    for (const width of [320, 390]) {
        await page.setViewportSize({ width, height: 844 });
        await expect.poll(() => isWhole(back), { message: `the link back keeps its title at ${width}px` }).toBe(true);
        for (const { name, side } of await targets(bar.locator('a, button')))
            soft(side, `${name} in the top bar at ${width}px`).toBeGreaterThanOrEqual(44);
    }

    // The heading of a post's own page names the page alone.
    await page.goto('/admin/forge/posts/1');
    const post = await page.getByRole('heading', { level: 1 }).innerText();
    for (const own of ['comments', 'tags', 'seo-preview']) {
        await page.goto(`/admin/forge/posts/1/${own}`);
        await soft(page.locator('[data-halogen-page-header]').getByText(post, { exact: true }), own).toBeVisible();
    }

    await page.goto('/admin/forge');
    const comment = cards(page, 'Pending comments').first();
    await comment.scrollIntoViewIfNeeded();
    for (const { name, side } of await targets(comment.locator('[data-column="post__title"] button')))
        soft(side, `${name} on a card`).toBeGreaterThanOrEqual(44);

    await page.goto('/admin/forge/website/settings');
    for (const { name, side } of await targets(page.getByRole('button', { name: 'Send a test email' })))
        soft(side, `${name} beside a label`).toBeGreaterThanOrEqual(43);
    await page.goto('/admin/forge/profile');
    for (const { side } of await targets(page.getByRole('button', { name: 'Show password' })))
        soft(side, 'the button that shows a password').toBeGreaterThanOrEqual(43);

    // The card's corner, under its checkbox.
    await page.goto('/admin/forge/posts');
    await soft(page.getByRole('main').locator('[data-page-actions-bar]'), "the main region holds the page's bar").toBeVisible();
    const card = cards(page, 'Posts').first();
    const box = (await card.boundingBox())!;
    await card.tap({ position: { x: 20, y: box.height - 5 } });
    await page.waitForURL(/\/admin\/forge\/posts\/\d+/);
    await context.close();
});

test('at 320 px a list keeps its search, its bulk actions and the way to the assistant', async ({ browser }) => {
    const page = await open(browser, { width: 320, density: 'comfortable', touch: true });
    const main = page.getByRole('main');

    await page.goto('/admin/forge/posts');
    await cards(page, 'Posts').first().getByRole('checkbox', { name: SELECT_RECORD }).check();
    // What the bar has no room for goes into its menu.
    const bar = main.getByRole('region', { name: 'Selected posts' });
    await expect(bar.getByRole('button', { name: 'Publish', exact: true })).toBeVisible();
    await bar.getByRole('button', { name: 'More', exact: true }).click();
    await expect(page.getByRole('menuitem', { name: 'Delete', exact: true })).toBeVisible();
    await page.keyboard.press('Escape');

    await page.goto('/admin/forge/posts/1/comments');
    const search = (await main.getByRole('textbox', { name: 'Search', exact: true }).boundingBox())!;
    expect(search.width, "the manager's search takes the whole of its field").toBeGreaterThanOrEqual(156);

    await main.locator('header').first().getByRole('button', { name: 'Search' }).click();
    await page.getByRole('option', { name: 'Ask the assistant' }).click();
    await expect(page.getByRole('dialog', { name: 'Assistant' })).toBeVisible();
    await page.context().close();
});

test("the comment queue's status and time sit level with each comment", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await signIn(page, 'moderator');
    await page.goto('/admin/forge/comments');
    await page.waitForLoadState('networkidle');
    // The moderator reads the queue under The Forge's Vietnamese name for it.
    const row = records(page.getByRole('table', { name: 'Bình luận', exact: true })).first();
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

// At 1040 px the Subscribers page's widgets share the content beside the sidebar, where the pie's card is narrower than
// its legend's one row: the drawing takes its card's width, and the legend wraps inside it.
test("a chart's legend stays inside its card", async ({ page }) => {
    await page.setViewportSize({ width: 1040, height: 900 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/subscribers');
    const widget = page.getByRole('region', { name: 'Subscribers by status', exact: true });
    await expect(widget).toBeVisible();
    const items = widget.getByRole('list', { name: 'Subscribers by status legend' }).getByRole('listitem');
    await expect(items.first()).toBeVisible();
    const card = (await widget.locator('[data-halogen-card]').boundingBox())!;
    const escaping: (string | null)[] = [];
    for (const item of await items.all()) {
        const box = (await item.boundingBox())!;
        const outside = box.x < card.x - 0.5 || box.x + box.width > card.x + card.width + 0.5;
        if (outside) escaping.push(await item.textContent());
    }
    expect(escaping, 'every item of the legend is inside the card').toEqual([]);
});

// The layouts that the panel's details hold in. A touch screen's controls reach 44 px.
const DETAILS = [
    { width: 1440, density: 'comfortable', touch: false },
    { width: 1440, density: 'compact', touch: false },
    { width: 390, density: 'comfortable', touch: true },
];
type Variant = (typeof DETAILS)[number];

async function open(browser: Browser, variant: Variant, role: Role = 'admin') {
    const context = await browser.newContext({
        viewport: { width: variant.width, height: 900 },
        isMobile: variant.touch,
        hasTouch: variant.touch,
        storageState: sessionFile(role),
    });
    const page = await context.newPage();
    if (variant.density === 'compact') await compactDensity(page);
    await openDashboard(page);
    return page;
}

const style = (locator: Locator, property: string, pseudo?: string) =>
    locator.evaluate(
        (element, [property, pseudo]) => getComputedStyle(element, pseudo).getPropertyValue(property),
        [property, pseudo] as const,
    );

async function heights(locators: Locator[]) {
    const found: Record<string, number> = {};
    for (const locator of locators) {
        for (const element of await locator.all()) {
            if (!(await element.isVisible())) continue;
            const name = (await element.getAttribute('aria-label')) ?? (await element.innerText()).trim();
            found[name || 'unnamed'] = Math.round((await element.boundingBox())!.height * 10) / 10;
        }
    }
    return found;
}

const short = (found: Record<string, number>) => Object.entries(found).filter(([, height]) => height < 43.5);

const sizes = (found: Record<string, number>) => new Set(Object.values(found).map(Math.round)).size;

// The box that clips a tab list is the list or the scroller around it, and one that scrolls sideways clips up and down
// too, the selected tab's line among what it would cut.
const clipsTabs = (list: Element) => {
    let box: Element | null = list;
    for (let depth = 0; box && depth < 3; box = box.parentElement, depth++) {
        if (getComputedStyle(box).overflowY !== 'visible') return box.scrollHeight > box.clientHeight;
    }
    return false;
};

test.describe("the panel's details hold", () => {
    for (const variant of DETAILS) {
        const at = `${variant.width} px, ${variant.density}${variant.touch ? ', touch' : ''}`;

        test(`a list's controls, table, actions, badges and tabs, ${at}`, async ({ browser }) => {
            const page = await open(browser, variant);
            await page.goto('/admin/forge/posts');
            await page.waitForLoadState('networkidle');
            const main = page.getByRole('main');
            const header = page.locator('[data-halogen-page-header]');

            const bars = {
                // A phone's page actions sit in the bar at the screen's end.
                actions: await heights(
                    ['button', 'link'].map((role) =>
                        page.getByRole('group', { name: 'Page actions' }).getByRole(role as 'button' | 'link'),
                    ),
                ),
                toolbar: await heights([
                    main.getByRole('textbox', { name: 'Search', exact: true }),
                    main.getByRole('button', { name: /^Filters/ }),
                    main.getByRole('button', { name: 'Display', exact: true }),
                    main.getByRole('button', { name: 'Export', exact: true }),
                ]),
                pager: await (async () => {
                    const pager = main.getByRole('navigation', { name: 'Pagination' });
                    await pager.scrollIntoViewIfNeeded();
                    const current = pager.getByRole('button', { name: /^Page 1\b/ }).first();
                    if (await current.isVisible()) await expect(current).toHaveAttribute('aria-current', 'page');
                    return heights([pager.getByRole('button'), pager.getByRole('combobox'), pager.getByRole('spinbutton')]);
                })(),
            };
            for (const [bar, controls] of Object.entries(bars)) {
                expect(Object.keys(controls).length, `the ${bar} show controls`).toBeGreaterThan(0);
                if (variant.touch) expect(short(controls), `the ${bar}'s controls reach 44 px`).toEqual([]);
                else expect(sizes(controls), `the ${bar}'s controls share one height: ${JSON.stringify(controls)}`).toBe(1);
            }
            const table = main.getByRole('table', { name: 'Posts', exact: true });

            // The selection bar lies over the table's header, or in the row above the cards, at its height.
            const record = records(table).or(cards(page, 'Posts')).first();
            const top = () => record.evaluate((row) => row.getBoundingClientRect().top + window.scrollY);
            const before = await top();
            await record.getByRole('checkbox', { name: SELECT_RECORD }).check();
            const bar = main.getByRole('region', { name: 'Selected posts' });
            await expect(bar.getByRole('button', { name: 'Delete', exact: true })).toBeVisible();
            await expect(main.getByRole('textbox', { name: 'Search', exact: true }), 'the toolbar stays').toBeVisible();
            expect(await top(), 'selecting a row moves no row').toBe(before);
            await record.getByRole('checkbox', { name: SELECT_RECORD }).uncheck();

            // A row's main action shows in words, without a hover.
            await page.mouse.move(0, 0);
            const publish = records(table)
                .or(cards(page, 'Posts'))
                .getByRole('button', { name: 'Publish', exact: true })
                .first();
            await publish.scrollIntoViewIfNeeded();
            await expect(publish).toBeVisible();
            expect(await style(publish, 'opacity'), 'it shows without a hover').toBe('1');

            // A card's actions are a line high, in the middle of its title's first line, with a touch's target in their
            // hit areas rather than in their size.
            if (variant.touch) {
                const card = cards(page, 'Posts').first();
                // The middle of the first line of the title's text, which the card's first link holds.
                const line = await card
                    .getByRole('link')
                    .first()
                    .evaluate((link) => {
                        const range = document.createRange();
                        // A renderer may mark its places with empty texts.
                        const texts = document.createTreeWalker(link, NodeFilter.SHOW_TEXT, (node) =>
                            node.nodeValue?.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP,
                        );
                        range.selectNodeContents(texts.nextNode()!);
                        const first = range.getClientRects()[0];
                        return first.top + first.height / 2;
                    });
                const menu = (await card.getByRole('button', { name: 'Open actions' }).boundingBox())!;
                expect(
                    Math.abs(menu.y + menu.height / 2 - line),
                    "a card's actions sit in the middle of its title's line",
                ).toBeLessThan(2);
            }

            // The list's tabs are line tabs, whose selected tab's line shows inside the list.
            const tabs = page.locator('[data-halogen-tabs]');
            await expect(tabs).toHaveAttribute('data-variant', 'line');
            expect(await tabs.evaluate(clipsTabs), "the tabs' row clips nothing").toBe(false);
            expect(await style(tabs.getByRole('tab', { selected: true }), 'opacity', '::after'), 'the line shows').toBe('1');
            await page.goto('/admin/forge/posts/1/comments');
            await page.waitForLoadState('networkidle');
            const related = await heights([header.getByRole('button'), header.getByRole('link')]);
            if (variant.touch) expect(short(related), "a related page's header reaches 44 px").toEqual([]);
            // The manager's actions leave the search its room, beside it or, on a phone, on a row of their own above it.
            const search = (await main.getByRole('textbox', { name: 'Search', exact: true }).boundingBox())!;
            expect(search.width, "the manager's search is 10rem wide or more").toBeGreaterThanOrEqual(160);
            await page.context().close();
        });

        test(`a record's tabs, header, fields and View, ${at}`, async ({ browser }) => {
            const page = await open(browser, variant);
            await page.goto('/admin/forge/posts/1/edit');
            await page.waitForLoadState('networkidle');
            const header = page.locator('[data-halogen-page-header]');

            // The record's pages are a row of tabs above the form, not a column beside it.
            const pages = page.getByRole('main').getByRole('navigation', { name: 'Pages' }).getByRole('tablist');
            await expect(pages).toHaveAttribute('data-orientation', 'horizontal');
            const content = page.getByRole('group', { name: 'Content', exact: true });
            const [row, form] = [(await pages.boundingBox())!, (await content.boundingBox())!];
            expect(row.y + row.height, 'the tabs sit above the form').toBeLessThanOrEqual(form.y);

            // The header's controls share one height, one row and one gap.
            const actions = header.getByRole('group', { name: 'Page actions' });
            // A phone's form holds the actions in its own bar, and leaves Discussion beside the title.
            const controls = await heights(
                (variant.touch ? [header, page.getByRole('group', { name: 'Page actions' })] : [actions]).flatMap((place) => [
                    place.getByRole('button'),
                    place.getByRole('link'),
                ]),
            );
            expect(controls, 'the header holds Discussion').toHaveProperty('Discussion');
            if (variant.touch) expect(short(controls), "the header's controls reach 44 px").toEqual([]);
            else expect(sizes(controls), "the header's controls share one height").toBe(1);
            if (!variant.touch) {
                const boxes = await actions.evaluate((group) =>
                    [...group.querySelectorAll('button, a')]
                        .filter((control) => (control as HTMLElement).checkVisibility() && !control.closest('[inert]'))
                        .map((control) => control.getBoundingClientRect())
                        .map(({ left, right, top }) => ({ left, right, top })),
                );
                expect(new Set(boxes.map((box) => Math.round(box.top))).size, 'in one row').toBe(1);
                const gaps = boxes.slice(1).map((box, index) => Math.round(box.left - boxes[index].right));
                expect(new Set(gaps).size, 'at one gap, Discussion too').toBe(1);
            }

            // A select's clear sits before its chevron, at the same place in each select.
            // The clear is in the select's frame: a searchable select's input group, or beside a plain one's trigger.
            const clearOffset = (name: string) =>
                page.getByRole('combobox', { name, exact: true }).evaluate((select) => {
                    const clear = select.parentElement!.querySelector('[aria-label="Clear"]');
                    if (!clear) return null;
                    let frame: Element = select;
                    while (Number.parseFloat(getComputedStyle(frame).borderRightWidth) === 0) frame = frame.parentElement!;
                    return Math.round(frame.getBoundingClientRect().right - clear.getBoundingClientRect().right);
                });
            await expect.poll(() => clearOffset('Subcategory'), 'the subcategory shows its clear').not.toBeNull();
            const [clear, other] = [await clearOffset('Subcategory'), await clearOffset('Category')];
            // The compact density's sizes are fractions of a pixel.
            expect(Math.abs(clear! - other!), "the clear sits where a select's clear sits").toBeLessThanOrEqual(1);

            // Beside an aside, each field fills its column, a number's too.
            const widths = await Promise.all(
                [
                    page.getByRole('spinbutton', { name: 'Reading time', exact: true }),
                    page.getByRole('spinbutton', { name: 'Fee', exact: true }),
                    page.getByRole('combobox', { name: 'Category', exact: true }),
                ].map((control) =>
                    control.evaluate((element) =>
                        (element.closest('[data-slot="input-group"]') ?? element).getBoundingClientRect().width,
                    ),
                ),
            );
            expect(Math.max(...widths) - Math.min(...widths), 'the fields of a column are as wide').toBeLessThanOrEqual(1);

            // The form's single-line fields and its toggles share one height, and with its buttons reach 44 px on touch.
            // A search or a box of chips is as high as the frame around its input.
            const frameHeight = (control: Locator) =>
                control.evaluate((element) => {
                    const frame = element.closest('[data-slot="input-group"], [data-slot="combobox-chips"]') ?? element;
                    return Math.round(frame.getBoundingClientRect().height * 10) / 10;
                });
            const sized: Record<string, number> = {};
            for (const [name, control] of [
                ['Title', page.getByRole('textbox', { name: 'Title', exact: true })],
                ['Category', page.getByRole('combobox', { name: 'Category', exact: true })],
                ['Subcategory', page.getByRole('combobox', { name: 'Subcategory', exact: true })],
                ['Tags', page.getByRole('combobox', { name: 'Tags', exact: true })],
            ] as const) {
                sized[name] = await frameHeight(control);
            }
            for (const stage of await page.getByRole('group', { name: 'Stage', exact: true }).first().getByRole('button').all()) {
                sized[`Stage ${await stage.innerText()}`] = await frameHeight(stage);
            }
            if (variant.touch) {
                for (const control of [
                    page.getByRole('button', { name: 'Save changes', exact: true }),
                    page.getByRole('link', { name: 'Cancel', exact: true }),
                ]) {
                    if (await control.isVisible()) sized[await control.innerText()] = await frameHeight(control);
                }
                expect(short(sized), "the form's fields and buttons reach 44 px").toEqual([]);
            } else {
                // The compact density's sizes are fractions of a pixel.
                const heights = Object.values(sized);
                expect(
                    Math.max(...heights) - Math.min(...heights),
                    `the form's fields share one height: ${JSON.stringify(sized)}`,
                ).toBeLessThanOrEqual(1);
            }

            // Every tab list on the record's pages draws line tabs, whose line nothing clips.
            for (const url of ['/admin/forge/posts/1/edit', '/admin/forge/staff?search=author%40example.com']) {
                await page.goto(url);
                if (url.includes('staff')) {
                    await records(page.getByRole('table', { name: 'Staff', exact: true }))
                        .or(cards(page, 'Staff'))
                        .first()
                        .getByRole('link')
                        .first()
                        .click();
                    await page.waitForURL(/\/staff\/\d+\/edit/);
                    const managers = page.getByRole('region', { name: 'Related records' });
                    await managers.scrollIntoViewIfNeeded();
                    // A manager's actions fold into More only once its toolbar's row is full.
                    await expect(
                        managers.getByRole('button', { name: 'Export', exact: true }),
                        "the posts' Export shows on a row with room for it",
                    ).toBeVisible();
                }
                await page.waitForLoadState('networkidle');
                const lists = [];
                for (const list of await page.getByRole('tablist').all()) {
                    if (!(await list.isVisible())) continue;
                    lists.push({
                        name: await list.getAttribute('aria-label'),
                        line: (await list.getAttribute('data-variant')) === 'line',
                        clips: await list.evaluate(clipsTabs),
                    });
                }
                expect(lists.length, `${url} has tabs`).toBeGreaterThan(0);
                expect(lists.filter((list) => !list.line || list.clips), `${url}'s tabs are line tabs, unclipped`).toEqual([]);
            }

            // The View page's comments are rows in their card, not cards inside it.
            await page.goto('/admin/forge/posts/1');
            await page.waitForLoadState('networkidle');
            const comments = page.getByRole('group', { name: /^Comments/ }).first();
            await comments.scrollIntoViewIfNeeded();
            // The section is lazy: its entries load once it shows, and its heading then counts them.
            await comments.getByRole('group', { name: 'Comments', exact: true }).waitFor();
            await expect(comments.getByRole('heading', { name: /^Comments \d+$/ })).toBeVisible();
            expect(
                await comments.evaluate((section) =>
                    [...section.querySelectorAll('*')]
                        .filter((part) => !part.matches('button, a, input, [role="button"], [data-halogen-badge]') && (part as HTMLElement).checkVisibility())
                        .filter((part) => {
                            const style = getComputedStyle(part);
                            return (
                                Number.parseFloat(style.borderTopWidth) > 0 &&
                                style.borderTopStyle !== 'none' &&
                                Number.parseFloat(style.borderTopLeftRadius) > 0
                            );
                        })
                        .map((part) => part.textContent?.trim().slice(0, 30)),
                ),
                'nothing in the section is a bordered, rounded box',
            ).toEqual([]);
            // And each hairline between two comments sits as far from the one above as from the one below.
            const hairlines = await comments.evaluate((section) =>
                [...section.querySelectorAll('*')]
                    .filter((list) => {
                        const rows = [...list.children];
                        const ruled = (row: Element) => Number.parseFloat(getComputedStyle(row).borderBottomWidth) > 0;
                        return rows.length > 1 && rows.slice(0, -1).every(ruled) && !ruled(rows.at(-1)!);
                    })
                    .flatMap((list) =>
                        [...list.children].slice(0, -1).map((row) => {
                            const next = row.nextElementSibling!;
                            const above = Number.parseFloat(getComputedStyle(row).paddingBottom);
                            const below =
                                next.getBoundingClientRect().top -
                                row.getBoundingClientRect().bottom +
                                Number.parseFloat(getComputedStyle(next).paddingTop);
                            return Math.round(below - above);
                        }),
                    ),
            );
            expect(hairlines.length, 'the comments are rows between hairlines').toBeGreaterThan(0);
            expect(hairlines.filter((offset) => offset !== 0), 'each hairline is midway between its rows').toEqual([]);
            await page.context().close();
        });

        test(`the shell, the dashboard, the overlays and the login, ${at}`, async ({ browser }) => {
            const page = await open(browser, variant);
            await page.goto('/admin/forge');
            await page.waitForLoadState('networkidle');

            // Every item of the sidebar has an icon and a child's label lines up with its
            // parent's, group labels carry no icon, counts are text, and the tenant's menu names the tenant under its
            // label alone, which tells it from the brand above it.
            if (variant.touch) await page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' }).click();
            const sidebar = page.locator('[data-halogen-sidebar]').or(page.getByRole('dialog', { name: 'Sidebar' })).first();
            const navigation = sidebar.locator('[data-halogen-navigation]');
            await navigation.waitFor();
            const items = await navigation.evaluate((nav) => {
                const label = (link: Element | null) => link?.querySelector('span')?.getBoundingClientRect().left;
                return {
                    bare: [...nav.querySelectorAll('[data-sidebar="menu-button"]')]
                        .filter((link) => !link.querySelector('svg'))
                        .map((link) => link.textContent),
                    misaligned: [...nav.querySelectorAll('[data-sidebar="menu-sub-button"]')]
                        .filter((child) => {
                            const parent = child.closest('[data-sidebar="menu-item"]')!.querySelector('[data-sidebar="menu-button"]');
                            return Math.abs(label(child)! - label(parent)!) > 1;
                        })
                        .map((child) => child.textContent),
                    iconed: [...nav.querySelectorAll('[data-sidebar="group-label"]')]
                        .filter((group) => group.firstElementChild?.tagName.toLowerCase() === 'svg')
                        .map((group) => group.textContent),
                    pills: [...nav.querySelectorAll('[data-sidebar="menu-badge"]')]
                        .filter((badge) => !/rgba\(0, 0, 0, 0\)|transparent/.test(getComputedStyle(badge).backgroundColor))
                        .map((badge) => badge.textContent),
                };
            });
            expect(items, 'the navigation is quiet and lined up').toEqual({ bare: [], misaligned: [], iconed: [], pills: [] });
            await expect(
                sidebar.getByRole('button', { name: /The Forge$/ }),
                "the tenant's menu names the tenant under its label",
            ).toHaveText(/^\s*Current publication\s*The Forge\s*$/);
            if (variant.touch) await page.keyboard.press('Escape');

            // The dashboard's filters sit in its header, with no card of their own, where a phone keeps
            // them behind a button so that the widgets start on the first screen, and every stat tile reads its label,
            // then its value with the sparkline at the row's end.
            const header = page.locator('[data-halogen-page-header]');
            if (variant.touch) {
                await expect(
                    header.getByRole('button', { name: /^Filters/ }),
                    "a phone's dashboard offers its filters from a button in its header",
                ).toBeVisible();
            } else {
                const filters = header.getByRole('form', { name: 'Filters' });
                await expect(filters, "the filters sit in the dashboard's header").toBeVisible();
                expect(
                    await filters.evaluate(
                        (form) => form.closest('[data-halogen-card], [data-halogen-section]') === null,
                    ),
                    'with no card of their own',
                ).toBe(true);
            }
            const tiles = await page.locator('[data-halogen-stat]').evaluateAll((stats) =>
                stats.map((stat) => {
                    const term = stat.querySelector('[role=term]')!.getBoundingClientRect();
                    const value = stat.querySelector('[role=definition]')!.getBoundingClientRect();
                    const line = stat.querySelector('[role=definition] svg')?.getBoundingClientRect();
                    return {
                        stat: stat.querySelector('[role=term]')!.textContent,
                        ordered: term.bottom <= value.top + 0.5 && Math.abs(term.left - value.left) <= 0.5,
                        sparkline: !line || Math.abs(line.right - value.right) <= 0.5,
                    };
                }),
            );
            expect(tiles.length, 'the dashboard has stat tiles').toBeGreaterThan(0);
            expect(
                tiles.filter((tile) => !tile.ordered || !tile.sparkline),
                'every tile has one layout',
            ).toEqual([]);

            await page.keyboard.press('ControlOrMeta+k');
            const palette = page.getByRole('dialog', { name: 'Command palette' });
            const search = palette.getByRole('combobox');
            await expect(search).toBeFocused();
            const hints = palette.getByText('Move', { exact: true });
            if (variant.width >= 768) await expect(hints, 'the palette hints its keys').toBeVisible();
            else await expect(hints, 'but not on a phone').toBeHidden();
            await page.keyboard.press('Escape');

            // The login's title starts at the card's start, no callout shows, and no field has a mark, as all are
            // required.
            const guest = await page.context().browser()!.newContext({
                viewport: { width: variant.width, height: 900 },
                isMobile: variant.touch,
                hasTouch: variant.touch,
            });
            const login = await guest.newPage();
            if (variant.density === 'compact') await compactDensity(login);
            await login.goto('/admin/login');
            const card = login.locator('[data-halogen-auth-card]');
            const [title, field] = [card.getByRole('heading', { level: 1 }), card.getByLabel('Email address')];
            const starts = await Promise.all([title, field].map(async (part) => Math.round((await part.boundingBox())!.x)));
            expect(new Set(starts).size, "the title starts where the form does").toBe(1);
            expect(await style(title, 'text-align'), 'the title is set at the start').toMatch(/start|left/);
            await expect(card.getByRole('note').or(card.getByRole('alert')), 'and no callout shows').toHaveCount(0);
            await expect(card.getByText('*', { exact: true }), 'and no mark').toHaveCount(0);
            await guest.close();
            await page.context().close();
        });
    }

    // The title gives way first, then the gaps, and under that the table scrolls with the actions at its end.
    test("a row's main action stays outside its menu, and its title readable, at every width of a table", async ({ page }) => {
        await signIn(page, 'admin');
        for (const width of [1440, 1300, 1024]) {
            await page.setViewportSize({ width, height: 900 });
            await page.goto('/admin/forge/posts?per_page=50');
            await page.waitForLoadState('networkidle');
            const table = page.getByRole('table', { name: 'Posts', exact: true });
            const row = records(table).filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) }).first();
            const publish = row.getByRole('button', { name: 'Publish', exact: true });
            await expect(publish, `${width} px`).toBeVisible();
            const [button, box] = await Promise.all([
                publish.boundingBox(),
                table.evaluate((element) => element.parentElement!.getBoundingClientRect().toJSON() as DOMRect),
            ]);
            expect(button!.x + button!.width, `it is in the table's view at ${width} px`).toBeLessThanOrEqual(box.right);
            // The dates of published posts are the widest values, and a title still shows about 35 characters.
            await expect(records(table).filter({ hasText: /\d{4}(,| at) \d/ }).first(), `a date at ${width} px`).toBeAttached();
            const title = await row.locator('[data-title-measure]').evaluate((cell) => cell.getBoundingClientRect().width);
            expect(title, `the title at ${width} px`).toBeGreaterThanOrEqual(width < 1300 ? 250 : 270);
            await row.getByRole('button', { name: /^Open actions for / }).click();
            await expect(page.getByRole('menuitem', { name: 'Delete', exact: true })).toBeVisible();
            await expect(page.getByRole('menuitem', { name: 'Publish', exact: true })).toHaveCount(0);
            await page.keyboard.press('Escape');
        }
    });

    // One rule for every list's card: a swatch leads the line under the title, and the action is on the facts' first line.
    test("a phone's record leads its description with its section and keeps its action level with its facts", async ({
        browser,
    }) => {
        const page = await open(browser, DETAILS[2]);
        await page.goto('/admin/forge/posts?search=The case for');
        await page.waitForLoadState('networkidle');
        const card = cards(page, 'Posts')
            .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
            .first();
        const middle = async (part: Locator) => {
            const box = (await part.boundingBox())!;
            return box.y + box.height / 2;
        };
        const section = card.getByRole('button', { name: 'Category', exact: true });
        const line = card.locator('[data-cell-description]');
        expect(Math.abs((await middle(section)) - (await middle(line))), 'the section is on the line').toBeLessThan(2);
        expect((await section.boundingBox())!.x, 'and leads it').toBeLessThan((await line.boundingBox())!.x);
        expect((await section.boundingBox())!.height, "and is a finger's target").toBeGreaterThanOrEqual(44);
        const publish = card.getByRole('button', { name: 'Publish', exact: true });
        const author = card.getByRole('definition').nth(1);
        expect(Math.abs((await middle(publish)) - (await middle(author))), 'Publish is level').toBeLessThan(3);
        await page.context().close();
    });

    test("a record's tabs take the focus on Tab, move it with the arrows and visit on Enter", async ({ page }) => {
        await signIn(page, 'admin');
        await page.goto('/admin/forge/posts/1/edit');
        await page.waitForLoadState('networkidle');
        const tabs = page.getByRole('main').getByRole('navigation', { name: 'Pages' });
        const edit = tabs.getByRole('tab', { name: 'Edit', exact: true });
        await page.getByRole('heading', { level: 1 }).focus();
        for (let stop = 0; stop < 20 && !(await edit.evaluate((tab) => tab === document.activeElement)); stop++) {
            await page.keyboard.press('Tab');
        }
        await expect(edit, 'Tab reaches the selected tab').toBeFocused();
        await page.keyboard.press('ArrowRight');
        await expect(tabs.getByRole('tab', { name: /^Comments/ }), 'an arrow moves the focus').toBeFocused();
        expect(new URL(page.url()).pathname, 'without a visit').toBe('/admin/forge/posts/1/edit');
        await page.keyboard.press('Enter');
        await page.waitForURL('/admin/forge/posts/1/comments');
        await expect(tabs.getByRole('tab', { name: /^Comments/ })).toHaveAttribute('aria-selected', 'true');
    });
});
