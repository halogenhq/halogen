// The panel's layout at every width: no page of The Forge is wider than the window at 1280, 1024, 834 and 390 px,
// so only a table's own box scrolls sideways, the top bar keeps the bell and the user menu on screen, and the sidebar
// opens over the page below 1024 px. It walks the dashboard, every list, a record's create, edit and View pages, the
// schema and custom pages, a cluster's members and the profile, as the admin, who sees them all. On a phone, the top bar sticks as the page
// scrolls, "Back to Posts" stands for the breadcrumbs, and the settings' header actions fold into one menu. It changes
// nothing.
import type { Page } from '@playwright/test';

import { cards, expect, logIn, test } from './support';

const WIDTHS = [1280, 1024, 834, 390];
/** Reports every page that overflows, rather than the first. */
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

/** The pages of a list's first record and its create page, which the list links to. */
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
    return [...create, `${base}/${key}`, `${base}/${key}/edit`];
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

/** How far the page reaches past the window's right edge, and the top bar's controls that end past it. */
function overflow(page: Page) {
    return page.evaluate(() => {
        const root = document.scrollingElement!;
        const offscreen = [...document.querySelectorAll('header button, header a')]
            .filter((element) => element.getBoundingClientRect().right > window.innerWidth + 0.5)
            .map((element) => element.getAttribute('aria-label') ?? element.textContent);
        return { past: root.scrollWidth - root.clientWidth, offscreen };
    });
}

test('no page is wider than the window at any width', async ({ page }) => {
    test.setTimeout(600_000);
    await logIn(page);
    // The page's own data, which a visit after the login rewrites, holds the member's sidebar.
    await page.reload();
    const pages = ['/admin', ...(await panelPages(page))];
    for (const list of [...pages]) {
        // The dashboard's links lead to the lists, not to records of its own.
        if (list === '/admin') continue;
        await page.goto(list);
        await page.waitForLoadState('networkidle');
        // A cluster's item leads to its first member, whose sub-navigation lists the others.
        const at = new URL(page.url()).pathname;
        for (const found of [...(await recordPages(page, at)), ...(await clusterPages(page))]) {
            if (!pages.includes(found)) pages.push(found);
        }
    }
    expect(pages, 'every list, form and page of the panel').toEqual(
        expect.arrayContaining(['/admin/posts', '/admin/posts/create', '/admin/meetups', '/admin/website/settings']),
    );

    for (const url of pages) {
        await page.setViewportSize({ width: WIDTHS[0], height: 900 });
        const response = await page.goto(url);
        expect(response?.status(), url).toBe(200);
        await page.waitForLoadState('networkidle');
        for (const width of WIDTHS) {
            await page.setViewportSize({ width, height: 900 });
            await soft
                .poll(() => overflow(page), { message: `${url} at ${width}px stays within the window` })
                .toEqual({ past: 0, offscreen: [] });
        }
    }
});

test('the sidebar opens over the page below 1024 px', async ({ page }) => {
    await logIn(page);
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle Sidebar' });

    await page.setViewportSize({ width: 1024, height: 900 });
    await expect(sidebar.getByRole('navigation', { name: 'Navigation' }), 'docked from lg up').toBeVisible();

    await page.setViewportSize({ width: 1023, height: 900 });
    await expect(sidebar, 'off-canvas below lg').toHaveCount(0);
    await toggle.click();
    await expect(page.getByRole('dialog').getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('the top bar stays on screen and the header folds on a phone', async ({ page }) => {
    await logIn(page);
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/posts');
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

    // The draft issue's three tools, the seed's last issue: on a phone the first stays a button and the
    // others fold into one menu.
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto('/admin/issues/6');
    const actions = page.getByRole('main');
    await expect(actions.getByRole('button', { name: 'Send test' })).toBeVisible();
    await expect(actions.getByRole('button', { name: 'Send', exact: true })).toHaveCount(0);
    await actions.getByRole('button', { name: 'Open actions' }).click();
    await expect(page.getByRole('menuitem', { name: 'Send', exact: true })).toBeVisible();
    await expect(page.getByRole('menuitem', { name: 'Edit' })).toBeVisible();
    await page.keyboard.press('Escape');

    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(actions.getByRole('button', { name: 'Send', exact: true })).toBeVisible();
    await expect(actions.getByRole('link', { name: 'Edit' })).toBeVisible();
    await expect(actions.getByRole('button', { name: 'Open actions' })).toHaveCount(0);
});
