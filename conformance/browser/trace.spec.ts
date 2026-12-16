// What a page of The Forge costs to open and to use, for its admin: the dashboard, the posts list and a post's form,
// each in a browser that has never seen the panel and again in a new tab, on the Forge whose pages the browser draws
// and on the one whose pages the server renders, then a letter typed, a row selected and the navigation's badges
// arriving. The round trips, the requests and the bytes have budgets (`trace-budgets.ts`). The milliseconds are a
// report, since they follow the machine. It takes Playwright's own `test`, since a route, as the other scenarios' map
// tiles have, turns the browser's cache off. `trace.config.ts` runs it.
import { expect, test as base, type Browser, type Locator, type Page } from '@playwright/test';

import { records, sessionFile, type RendererOptions } from './support';
import { interact, observe, open, rounds, type Interaction, type PageLoad } from './trace';
import { budgets, ssrBudgets, type Counts } from './trace-budgets';

const test = base.extend<Pick<RendererOptions, 'ssrURL'>>({ ssrURL: ['', { option: true }] });

const posts = (page: Page) => records(page.getByRole('table', { name: 'Posts', exact: true }));

// Each page with its address and what shows once it is usable.
const pages: Record<keyof typeof budgets, { path: string; ready: (page: Page) => Locator }> = {
    Dashboard: { path: '/admin/forge', ready: (page) => page.getByRole('link', { name: /^Pending comments/ }) },
    'Posts list': { path: '/admin/forge/posts', ready: (page) => posts(page).first() },
    'Post edit': {
        path: '/admin/forge/posts/1/edit',
        ready: (page) => page.getByRole('combobox', { name: 'Category', exact: true }),
    },
};
type PageName = keyof typeof pages;

const asAdmin = (browser: Browser) => browser.newContext({ storageState: sessionFile('admin') });

const names = Object.keys(pages) as PageName[];

for (const [name, renderedBy] of names.flatMap((name) => [[name, 'browser'] as const, [name, 'server'] as const])) {
    test(`${name}, rendered by the ${renderedBy}, loads within its budget`, async ({ browser, ssrURL }) => {
        const isServers = renderedBy === 'server';
        test.skip(isServers && !ssrURL, 'BASE_URL names the one Forge');
        const { path, ready } = pages[name];
        const url = isServers ? ssrURL + path : path;
        const [held, free] = [await asAdmin(browser), await asAdmin(browser)];
        const loads: PageLoad[] = [];
        for (const load of ['cold', 'repeat'] as const) {
            const turned = await held.newPage();
            const counted = await rounds(turned, url, ready(turned), load);
            await turned.close();
            const timed = await free.newPage();
            const { counts, ...report } = await open(timed, url, ready(timed));
            await timed.close();
            loads.push({
                page: name,
                load,
                renderedBy,
                counts: { ...counted.counts, ...counts },
                budget: isServers ? ssrBudgets[load] : budgets[name][load],
                ...report,
                rounds: counted.turns,
            });
        }
        await Promise.all([held.close(), free.close()]);
        await attach('loads', loads);

        for (const { load, counts, budget } of loads) {
            for (const [count, most] of Object.entries(budget) as [keyof Counts, number][]) {
                expect.soft(counts[count], `${name}, ${load}: ${count} within its budget`).toBeLessThanOrEqual(most);
            }
        }
    });
}

test('a letter typed in the post form', async ({ browser }) => {
    const page = await opened(browser, 'Post edit');
    const title = page.getByLabel('Title', { exact: true });
    const type = (text: string) => title.pressSequentially(text, { delay: 100 });
    // The first letters also show the form's unsaved changes.
    await type('and ');
    const text = 'what a letter costs ';
    await report(page, await interact(page, { action: 'A letter typed', times: text.length }, () => type(text)));
});

test('a row selected in the posts list', async ({ browser }) => {
    const page = await opened(browser, 'Posts list');
    const boxes = (await posts(page).getByRole('checkbox', { name: 'Select row' }).all()).slice(0, 9);
    const bar = page.getByRole('region', { name: 'Selected posts' });
    // The first selection loads the bar of the selection's actions.
    await boxes[0].click();
    await bar.waitFor();
    await boxes[0].click();
    await bar.waitFor({ state: 'detached' });
    // Clicks at places read beforehand, so that finding each box isn't counted as the page's work. The rows sit in the
    // middle of the window, clear of the header and the selection's bar.
    await boxes[4].evaluate((box) => box.scrollIntoView({ block: 'center' }));
    const places = await Promise.all(boxes.map(async (box) => (await box.boundingBox())!));
    const toggle = async () => {
        for (const { x, y, width, height } of places) await page.mouse.click(x + width / 2, y + height / 2);
    };
    await report(page, await interact(page, { action: 'A row selected', times: boxes.length }, toggle));
});

test("the navigation's badges arrive on the posts list", async ({ browser }) => {
    const page = await opened(browser, 'Posts list');
    const times = 10;
    const reload = () =>
        page.evaluate(async (times) => {
            // The panel's own router, which the import map resolves.
            const specifier = '@inertiajs/core';
            const { router } = await import(specifier);
            for (let time = 0; time < times; time++) {
                await new Promise<void>((resolve) =>
                    router.reload({ only: ['navigationBadges'], onFinish: () => resolve() }),
                );
            }
        }, times);
    await report(page, await interact(page, { action: 'A badge response', times, isEvent: false }, reload));
});

async function opened(browser: Browser, name: PageName) {
    const { path, ready } = pages[name];
    const page = await (await asAdmin(browser)).newPage();
    await observe(page);
    await page.goto(path);
    await ready(page).waitFor();
    await page.waitForLoadState('networkidle');
    return page;
}

async function report(page: Page, interactions: Interaction[]) {
    await page.context().close();
    await attach('interactions', interactions);
}

const attach = (name: string, body: unknown) =>
    test.info().attach(name, { body: JSON.stringify(body), contentType: 'application/json' });
