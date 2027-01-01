// What a phone, or a narrow window, leaves little room for: the labels beside a chart's horizontal bars, the placeholders
// of an overview's figures and of the parts that load after their page, a host's wide buttons beside a page's title and
// in the top bar, a dashboard's buttons beside its title and the chart that it leaves out, the label of a row's action,
// the environment's name, a list's tabs, and the toolbar of a table in the rich editor. The Forge has no horizontal
// chart, no environment and no buttons of its own in those places, so the page's props bring them.
import type { Locator, Page } from '@playwright/test';

import { expect, hold, records, staff, test, withPage } from './support';

test.use({ storageState: staff('admin') });

// A page may still load its deferred props through `changeProps` as its test ends.
test.afterEach(({ page }) => page.unrouteAll({ behavior: 'ignoreErrors' }));

const PHONE = { width: 390, height: 844 };

type Props = Record<string, unknown>;

/** Changes the props of each page and partial reload that the panel answers. */
async function changeProps(page: Page, change: (props: Props) => void) {
    // Chrome lets no document that Playwright answers reach the loopback address, where Pusher's connection to Reverb goes,
    // so a socket that answers nothing stands in for it.
    await page.routeWebSocket(
        (url) => url.pathname.startsWith('/app/'),
        () => {},
    );
    await page.route(
        ({ pathname }) => pathname.startsWith('/admin/forge'),
        async (route) => {
            const response = await route.fetch();
            const text = await response.text();
            const changed = (json: string) => {
                const answer = JSON.parse(json) as { props: Props };
                change(answer.props);
                return JSON.stringify(answer);
            };
            if (response.headers()['x-inertia']) return route.fulfill({ response, body: changed(text) });
            return route.fulfill({ response, body: withPage(text, changed) });
        },
    );
}

/** The room between the title's text and the nearest of the header's buttons, in pixels. */
const besideTitle = (page: Page) =>
    page.locator('[data-slot="page-actions"]').evaluate((actions) => {
        const title = document.createRange();
        title.selectNodeContents(document.querySelector('h1')!);
        const starts = [...actions.querySelectorAll('button')]
            .filter((button) => button.checkVisibility({ visibilityProperty: true }))
            .map((button) => button.getBoundingClientRect().left);
        return Math.min(...starts) - title.getBoundingClientRect().right;
    });

test.describe('the header of a dashboard on a phone', () => {
    test.use({ viewport: { width: 360, height: 780 }, isMobile: true, hasTouch: true });

    test('keeps its buttons off the title, while the user arranges it too', async ({ page }) => {
        await page.goto('/admin/forge/audience');
        // A table of the dashboard has filters too.
        const header = page.locator('[data-slot="page-actions"]');
        const customize = header.getByRole('button', { name: 'Customize', exact: true });
        const filters = header.getByRole('button', { name: 'Filters', exact: true });
        await expect(customize).toBeVisible();
        await expect(filters).toBeVisible();
        expect(await besideTitle(page), 'the filters and Customize stand beside the title').toBeGreaterThan(0);

        await customize.tap();
        await expect(header.getByRole('button', { name: 'Reset', exact: true })).toBeVisible();
        const done = header.getByRole('button', { name: 'Done', exact: true });
        await expect(done).toBeVisible();
        await expect(filters, 'the tools take the place of the filters').toBeHidden();
        expect(await besideTitle(page), 'the tools stand beside the title').toBeGreaterThan(0);
        const handle = await page
            .getByRole('button', { name: /^Reorder / })
            .first()
            .boundingBox();
        const tools = await done.boundingBox();
        expect(handle!.y, "the first widget's handle stands under the tools").toBeGreaterThan(tools!.y + tools!.height);

        await done.tap();
        await expect(filters).toBeVisible();
    });
});

test("a dashboard leaves out on a phone the chart that it shows from a wider grid", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto('/admin/forge/audience');
    const chart = page.getByRole('region', { name: 'New subscribers', exact: true });
    await expect(chart).toBeVisible();
    await page.setViewportSize(PHONE);
    await expect(chart).toBeHidden();
    await expect(page.getByRole('region', { name: 'Pending comments', exact: true })).toBeVisible();
});

test("a row's action keeps its name where a narrow table shows its icon alone", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/topics');
    const rename = records(page.getByRole('table', { name: 'Topics', exact: true }))
        .first()
        .getByRole('button', { name: 'Rename', exact: true });
    const label = rename.getByText('Rename', { exact: true });
    await expect(label).toBeVisible();
    await page.setViewportSize({ width: 1024, height: 900 });
    await expect(label).toBeHidden();
    await expect(rename, 'its icon stands for the label, under the same name').toBeVisible();
    await expect(rename.locator('svg').first()).toBeVisible();
});

test("a phone's top bar tells a screen reader the environment", async ({ page }) => {
    await page.setViewportSize(PHONE);
    await changeProps(page, (props) => {
        if (props.panel) Object.assign(props.panel, { environment: { label: 'Staging', color: 'warning' } });
    });
    await page.goto('/admin/forge/posts');
    await expect(page.getByText('Environment: Staging', { exact: true })).toBeVisible();
});

test('a horizontal bar names its category whole in up to half of the chart', async ({ page }) => {
    await page.setViewportSize(PHONE);
    await changeProps(page, (props) => {
        const chart = props['widget:posts-by-category'];
        if (!chart) return;
        Object.assign(chart, {
            type: 'bar',
            horizontal: true,
            labels: ['Letters from our readers', 'Tutorials for the newly arrived team'],
            datasets: [{ label: 'Posts', data: [9, 5] }],
        });
    });
    await page.goto('/admin/forge');
    const widget = page.getByRole('region', { name: 'Published posts by section', exact: true });
    const labels = widget.locator('[data-halogen-chart-labels]');
    await expect(labels.first(), 'a label with the room is whole').toHaveText('Letters from our readers');
    const long = labels.nth(1);
    await expect(long, 'a longer one ends in an ellipsis').toHaveText(/^Tutorials for the newly.*…$/);
    const width = (locator: Locator) => locator.evaluate((element) => element.getBoundingClientRect().width);
    const half = (await width(widget.getByRole('application').first())) / 2;
    expect(await width(long), 'and takes up to half of the chart').toBeLessThanOrEqual(half + 1);
});

test("an overview's placeholder is as high as its card", async ({ page }) => {
    await page.goto('/admin/forge/screens');
    const screen = await page
        .getByRole('link', { name: 'Publishing this quarter', exact: true })
        .last()
        .getAttribute('href');
    for (const width of [PHONE.width, 1440]) {
        await page.setViewportSize({ width, height: 900 });
        const release = await hold(page, /\/screens\/[^/]+\/.+/);
        await page.goto(screen!);
        const placeholder = page.getByRole('status', { name: 'Loading', exact: true });
        await expect(placeholder).toBeVisible();
        const held = (await placeholder.boundingBox())!.height;
        release();
        const card = page.locator('[data-halogen-card]').filter({ has: page.locator('[data-halogen-stat]') });
        await expect(card).toBeVisible();
        expect(Math.abs((await card.boundingBox())!.height - held), `at ${width} px`).toBeLessThan(4);
    }
});

test.describe("a host's wide buttons", () => {
    const LABEL = 'Send to the printers';

    async function placeButtons(page: Page, hooks: string[]) {
        await page.route('**/e2e-wide-button.js', (route) =>
            route.fulfill({
                contentType: 'text/javascript',
                body: `import { registerHalogenElement } from '@halogenhq/core/registry';
                    customElements.define('e2e-wide-button', class extends HTMLElement {
                        connectedCallback() {
                            this.innerHTML = '<button style="white-space: nowrap; padding: 0 12px">${LABEL}</button>';
                        }
                    });
                    registerHalogenElement('E2eWideButton', 'e2e-wide-button', async () => {});`,
            }),
        );
        await changeProps(page, ({ panel }) => {
            if (!panel) return;
            const shared = panel as { assetModules: object[]; renderHooks: object[] };
            shared.assetModules.push({ url: '/e2e-wide-button.js', components: ['E2eWideButton'] });
            shared.renderHooks.push(...hooks.map((hook) => ({ hook, component: 'E2eWideButton', props: {} })));
        });
    }

    for (const width of [800, 1024, 1440]) {
        test(`leave the title its line at ${width} px`, async ({ page }) => {
            await page.setViewportSize({ width, height: 900 });
            const [before, after] = ['pageHeaderActionsBefore', 'pageHeaderActionsAfter'];
            await placeButtons(page, [before, before, after, after]);
            await page.goto('/admin/forge/issues');
            const buttons = page.getByRole('button', { name: LABEL, exact: true });
            await expect(buttons).toHaveCount(4);
            // The font narrows the title as it arrives, and moves the actions after it.
            await page.evaluate(() => document.fonts.ready);
            const title = page.getByRole('heading', { level: 1, name: 'Issues', exact: true });
            const { x, width: room, height } = (await title.boundingBox())!;
            expect(height, 'the title is one line').toBeLessThan(50);
            const main = (await page.getByRole('main').boundingBox())!;
            for (const action of [
                ...(await buttons.all()),
                page.getByRole('link', { name: 'New issue', exact: true }),
            ]) {
                const box = (await action.boundingBox())!;
                expect(box.x, 'an action starts after the title').toBeGreaterThanOrEqual(x + room);
                expect(box.x + box.width, 'and ends in the page').toBeLessThanOrEqual(main.x + main.width);
            }
        });
    }

    for (const width of [PHONE.width, 800, 1024]) {
        test(`scroll in the top bar, which keeps its own buttons in view at ${width} px`, async ({ page }) => {
            await page.setViewportSize({ width, height: 844 });
            await placeButtons(page, ['topbarStart', 'globalSearchBefore', 'globalSearchAfter', 'topbarEnd']);
            await page.goto('/admin/forge/issues');
            const bar = page.locator('[data-halogen-topbar]');
            const buttons = bar.getByRole('button', { name: LABEL, exact: true });
            await expect(buttons).toHaveCount(4);
            for (const name of [/^Search/, /^Notifications/, /^Linh Tran/]) {
                await expect(bar.getByRole('button', { name }).first()).toBeInViewport({ ratio: 1 });
            }
            const badge = bar.locator('[data-halogen-environment="badge"] [data-halogen-badge] > span');
            if (await badge.isVisible()) {
                expect(await badge.evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
            }
            for (const button of await buttons.all()) {
                await button.focus();
                await expect(button).toBeInViewport();
            }
        });
    }
});

// The rows that a new table has at least.
async function writeTable(page: Page, rows: number) {
    await page.goto('/admin/forge/posts/create');
    const editor = page.getByRole('textbox', { name: 'Content' });
    await editor.click();
    await page.keyboard.type('The line over the table');
    await page.keyboard.press('Enter');
    const formatting = page.getByRole('toolbar', { name: 'Formatting of Content' });
    const table = formatting.getByRole('button', { name: 'Table', exact: true });
    if (await table.isVisible()) await table.click();
    else {
        await formatting.getByRole('button', { name: 'More formatting', exact: true }).click();
        await page.getByRole('menu').getByText('Table', { exact: true }).click();
    }
    const cells = editor.getByRole('cell').or(editor.getByRole('columnheader'));
    await cells.first().click();
    // Tab goes to the next cell, and from the last to a new row's first.
    while ((await editor.getByRole('row').count()) < rows) await page.keyboard.press('Tab');
    return {
        editor,
        cells,
        toolbar: page.getByRole('toolbar', { name: 'Table formatting', exact: true }),
    };
}

const box = async (locator: Locator) => (await locator.boundingBox())!;

for (const width of [PHONE.width, 1440]) {
    test(`a table's toolbar covers no line of the text at ${width} px`, async ({ page }) => {
        await page.setViewportSize({ width, height: 844 });
        const { editor, cells, toolbar } = await writeTable(page, 3);
        await editor.getByRole('paragraph').last().click();
        await page.keyboard.type('The line under the table');
        await cells.first().click();
        await expect(toolbar).toBeVisible();
        for (const text of ['The line over the table', 'The line under the table']) {
            await expect
                .poll(
                    async () => {
                        const line = await box(editor.getByText(text, { exact: true }));
                        const bar = await box(toolbar);
                        return bar.y >= line.y + line.height || bar.y + bar.height <= line.y;
                    },
                    { message: text },
                )
                .toBe(true);
        }
    });
}

test("a tall table's toolbar stays in the window, on the rows that the cursor isn't in", async ({ page }) => {
    await page.setViewportSize(PHONE);
    const { editor, cells, toolbar } = await writeTable(page, 24);
    // Beside a narrower table there is room for the toolbar.
    await cells.first().click();
    await page.keyboard.type('A heading as wide as the text');
    const main = page.getByRole('toolbar', { name: 'Formatting of Content' });
    const save = page.locator('[data-sticky-action-bar]');
    const rows = editor.getByRole('row');
    for (const [row, block] of [
        [0, 'center'],
        [12, 'center'],
        [12, 'end'],
    ] as const) {
        await rows.nth(row).evaluate((element, at) => element.scrollIntoView({ block: at }), block);
        await cells.nth(row * 3).click();
        await expect(toolbar).toBeVisible();
        await expect
            .poll(async () => {
                const [bar, table, own, top, bottom] = [
                    toolbar,
                    editor.locator('tbody'),
                    rows.nth(row),
                    main,
                    save,
                ].map(box);
                const { y, height } = await bar;
                const line = await own;
                return {
                    onTable: y >= (await table).y - 1,
                    underMain: y >= (await top).y + (await top).height - 1,
                    overSave: y + height <= (await bottom).y + 1,
                    offRow: y >= line.y + line.height || y + height <= line.y,
                };
            }, `row ${row} at the ${block}`)
            .toEqual({ onTable: true, underMain: true, overSave: true, offRow: true });
    }
});

test("a table's toolbar goes with its table, before it reaches the page's header", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 844 });
    const { editor, cells, toolbar } = await writeTable(page, 3);
    await editor.getByRole('paragraph').last().click();
    for (let line = 0; line < 30; line++) await page.keyboard.press('Enter');
    await cells.first().click();
    await expect(toolbar).toBeVisible();
    const main = page.getByRole('toolbar', { name: 'Formatting of Content' });
    const table = editor.locator('tbody');
    const scrollTo = async (bottom: number) => {
        const line = await box(main);
        const { y, height } = await box(table);
        await page.mouse.wheel(0, y + height - (line.y + line.height) - bottom);
    };
    await expect(async () => {
        await scrollTo(-40);
        await expect(toolbar).toBeHidden({ timeout: 500 });
    }).toPass();
    await expect(async () => {
        await scrollTo(200);
        await expect(toolbar).toBeVisible({ timeout: 500 });
    }).toPass();
});

// The parts of a page whose code comes after it, each in its place from the start.
for (const { name, url, parts, stays, viewport = PHONE } of [
    {
        name: "a list's filters",
        url: '/admin/forge/subscribers',
        parts: /quick-filter/,
        stays: (page: Page) => page.getByRole('button', { name: 'Reset', exact: true }),
    },
    {
        name: "a list's groups",
        url: '/admin/forge/comments',
        parts: /data-table-group-row/,
        stays: (page: Page) => records(page.getByRole('table', { name: 'Comments', exact: true })).last(),
        // A phone has cards, whose groups come with them.
        viewport: { width: 1440, height: 844 },
    },
    {
        name: "a page's discussion",
        url: '/admin/forge/posts/57/edit',
        parts: /discussion-button/,
        stays: (page: Page) => page.getByRole('heading', { level: 1 }),
    },
    {
        name: 'a locked text',
        url: '/admin/forge/posts/57/edit',
        parts: /rich-editor/,
        stays: (page: Page) =>
            page
                .getByRole('group')
                .filter({ has: page.getByText('Content', { exact: true }) })
                .last(),
    },
]) {
    test(`${name} takes its room before its code has loaded`, async ({ page }) => {
        await page.setViewportSize(viewport);
        const release = await hold(page, parts);
        await page.goto(url);
        const part = stays(page);
        await part.waitFor();
        const before = await box(part);
        const loaded = page.waitForResponse(parts);
        release();
        await loaded;
        await page.waitForLoadState('networkidle');
        const after = await box(part);
        for (const side of ['x', 'y', 'width', 'height'] as const) {
            expect(Math.abs(after[side] - before[side]), side).toBeLessThan(4);
        }
    });
}

test.describe('the tabs of a list', () => {
    test.use({ storageState: staff('moderator') });

    test("show a phone each label whole, in the moderator's Vietnamese", async ({ page }) => {
        await page.setViewportSize(PHONE);
        await page.goto('/admin/forge/posts');
        const label = page.getByRole('tab').getByText('Chưa có người duyệt', { exact: true });
        await label.waitFor();
        expect(await label.evaluate((element) => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(0);
    });
});
