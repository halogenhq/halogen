// The panel's layout at every width (D45), in light mode, since the scheme changes colours alone: a test for each page
// of The Forge that the admin reaches, and for each that the editor reaches in Vietnamese, whose labels run longer, at
// 320, 390 and 768 px with touch and at 1024, 1280, 1440 and 1920 px with a mouse. WCAG's reflow asks for 320 px, which
// is also a 1280 px window at 400%. Beside them: the sidebar, the phone's top bar, a list's controls at 320 px, the
// meetups' calendar and a field in two languages on a phone, a chart's legend, a finger's targets, and a row's main
// action. It changes nothing.
import type { Browser, Locator, Page } from '@playwright/test';

import {
    cards,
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
    expect((await create.boundingBox())!.height, "it is a finger's target").toBeGreaterThanOrEqual(44);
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
    const page = await open(browser, 320);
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

async function open(browser: Browser, width: number) {
    const context = await browser.newContext({
        viewport: { width, height: 900 },
        isMobile: true,
        hasTouch: true,
        storageState: sessionFile('admin'),
    });
    const page = await context.newPage();
    await openDashboard(page);
    return page;
}

/** The controls that show and are under 44 px high, a finger's target. A field is as high as the frame around it. */
async function short(controls: Locator[]) {
    const found: string[] = [];
    let shown = 0;
    for (const locator of controls) {
        for (const control of await locator.all()) {
            if (!(await control.isVisible())) continue;
            shown++;
            const { name, height } = await control.evaluate((element) => ({
                name: element.getAttribute('aria-label') ?? element.textContent?.trim(),
                height: (
                    element.closest('[data-slot="input-group"], [data-slot="combobox-chips"]') ?? element
                ).getBoundingClientRect().height,
            }));
            if (height < 43.5) found.push(`${name}: ${height}`);
        }
    }
    expect(shown, 'the controls show').toBeGreaterThan(0);
    return found;
}

test("a phone's controls reach 44 px in a list, its pager, a record's header and its form", async ({ browser }) => {
    const page = await open(browser, 390);
    const main = page.getByRole('main');
    const header = page.locator('[data-halogen-page-header]');
    const actions = page.getByRole('group', { name: 'Page actions' });
    const all = (place: Locator) => [place.getByRole('button'), place.getByRole('link')];

    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    expect(await short(all(actions)), "the page's actions").toEqual([]);
    const toolbar = [
        main.getByRole('textbox', { name: 'Search', exact: true }),
        main.getByRole('button', { name: /^Filters/ }),
        main.getByRole('button', { name: 'Display', exact: true }),
        main.getByRole('button', { name: 'Export', exact: true }),
    ];
    expect(await short(toolbar), 'the toolbar').toEqual([]);
    const section = cards(page, 'Posts').getByRole('button', { name: 'Category', exact: true });
    expect(await short([section.first()]), "a card's section").toEqual([]);
    const pager = main.getByRole('navigation', { name: 'Pagination' });
    await pager.scrollIntoViewIfNeeded();
    expect(await short(['button', 'combobox', 'spinbutton'].map((role) => pager.getByRole(role as 'button'))), 'the pager').toEqual([]);

    await page.goto('/admin/forge/posts/1/comments');
    await page.waitForLoadState('networkidle');
    expect(await short(all(header)), "a related page's header").toEqual([]);

    await page.goto('/admin/forge/posts/1/edit');
    await page.waitForLoadState('networkidle');
    await expect(header.getByRole('button', { name: 'Discussion' })).toBeVisible();
    expect(await short([...all(header), ...all(actions)]), "a record's header").toEqual([]);
    const form = [
        page.getByRole('textbox', { name: 'Title', exact: true }),
        ...['Category', 'Subcategory', 'Tags'].map((name) => page.getByRole('combobox', { name, exact: true })),
        page.getByRole('group', { name: 'Stage', exact: true }).first().getByRole('button'),
        page.getByRole('button', { name: 'Save changes', exact: true }),
        page.getByRole('link', { name: 'Cancel', exact: true }),
    ];
    expect(await short(form), 'the form').toEqual([]);
    await page.context().close();
});

for (const width of [1440, 390]) {
    test(`selecting a post moves no row, and its main action shows without a hover, at ${width} px`, async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await signIn(page, 'admin');
        await page.goto('/admin/forge/posts');
        await page.waitForLoadState('networkidle');
        const main = page.getByRole('main');
        const posts = records(main.getByRole('table', { name: 'Posts', exact: true })).or(cards(page, 'Posts'));
        const top = () => posts.first().evaluate((row) => row.getBoundingClientRect().top + window.scrollY);
        const before = await top();
        await posts.first().getByRole('checkbox', { name: SELECT_RECORD }).check();
        const bar = main.getByRole('region', { name: 'Selected posts' });
        await expect(bar.getByRole('button', { name: 'Delete', exact: true })).toBeVisible();
        await expect(main.getByRole('textbox', { name: 'Search', exact: true }), 'the toolbar stays').toBeVisible();
        expect(await top()).toBe(before);

        await page.mouse.move(0, 0);
        const publish = posts.getByRole('button', { name: 'Publish', exact: true }).first();
        await publish.scrollIntoViewIfNeeded();
        await expect(publish).toHaveCSS('opacity', '1');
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
