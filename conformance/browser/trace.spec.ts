// What a page of The Forge costs to open and to use, for its admin: the dashboard, the posts list and a post's form,
// each in a browser that has never seen the panel and again in a new tab, then a letter typed, a row selected and the
// navigation's badges arriving. The round trips, the requests and the bytes have budgets (`trace-budgets.ts`). The
// milliseconds are a report, since they follow the machine. It takes Playwright's own `test`, since a route, as the
// other scenarios' map tiles have, turns the browser's cache off. `trace.config.ts` runs it.
import { expect, test, type Browser, type Locator, type Page } from '@playwright/test';

import { backend } from './backend';
import { records, sessionFile } from './support';
import { interact, observe, open, rounds, type Interaction, type PageLoad } from './trace';
import { budgets, type Counts } from './trace-budgets';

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

for (const name of Object.keys(pages) as PageName[]) {
    const { path, ready } = pages[name];
    test(`${name} loads within its budget`, async ({ browser }) => {
        const [held, free] = [await asAdmin(browser), await asAdmin(browser)];
        const loads: PageLoad[] = [];
        for (const load of ['cold', 'repeat'] as const) {
            const counted = await held.newPage();
            const turns = await rounds(counted, path, ready(counted), load);
            await counted.close();
            const timed = await free.newPage();
            const { counts, ...report } = await open(timed, path, ready(timed));
            await timed.close();
            const { kB, ...budget } = budgets[name][load];
            loads.push({
                page: name,
                load,
                counts: { ...turns, ...counts },
                budget: { ...budget, kB: kB[backend.name] },
                ...report,
            });
        }
        await Promise.all([held.close(), free.close()]);
        await attach('loads', loads);

        for (const { load, counts, budget } of loads) {
            for (const count of Object.keys(budget) as (keyof Counts)[]) {
                expect
                    .soft(counts[count], `${name}, ${load}: ${count} within its budget`)
                    .toBeLessThanOrEqual(budget[count]);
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
    const boxes = await posts(page).getByRole('checkbox', { name: 'Select row' }).all();
    const bar = page.getByRole('region', { name: 'Selected posts' });
    // The first selection loads the bar of the selection's actions.
    await boxes[0].click();
    await bar.waitFor();
    await boxes[0].click();
    await bar.waitFor({ state: 'detached' });
    const toggle = async () => {
        for (const box of boxes) await box.click();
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
    await pages
        .find(([, other]) => other === path)![2](page)
        .waitFor();
    await page.waitForLoadState('networkidle');
    return page;
}

async function report(page: Page, interactions: Interaction[]) {
    await page.context().close();
    await attach('interactions', interactions);
}

const attach = (name: string, body: unknown) =>
    test.info().attach(name, { body: JSON.stringify(body), contentType: 'application/json' });
