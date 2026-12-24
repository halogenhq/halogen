// What a phone, or a narrow window, leaves little room for: the labels beside a chart's horizontal bars, the placeholders
// of an overview's figures, a host's wide buttons beside a page's title and in the top bar, and the toolbar under a table
// of the rich editor. The Forge has no horizontal chart and no buttons of its own in those places, so the page's props
// bring them.
import type { Locator, Page } from '@playwright/test';

import { expect, hold, staff, test } from './support';

test.use({ storageState: staff('admin') });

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
            return route.fulfill({
                response,
                body: text.replace(
                    /(<script data-page="app"[^>]*>)([\s\S]*?)(<\/script>)/,
                    (_, open: string, json: string, close: string) =>
                        open + changed(json).replaceAll('<', '\\u003c') + close,
                ),
            });
        },
    );
}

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
    expect(await width(long), 'which it fills').toBeGreaterThan(half - 16);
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
        expect(Math.abs((await card.boundingBox())!.height - held), `at ${width} px`).toBeLessThan(2);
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

    test("scroll in a phone's top bar, which keeps its own buttons in view", async ({ page }) => {
        await page.setViewportSize(PHONE);
        await placeButtons(page, ['topbarStart', 'globalSearchBefore', 'topbarEnd']);
        await page.goto('/admin/forge/issues');
        const bar = page.locator('[data-halogen-topbar]');
        const buttons = bar.getByRole('button', { name: LABEL, exact: true });
        await expect(buttons).toHaveCount(3);
        for (const name of ['Search', /^Notifications/, /^Linh Tran/]) {
            await expect(bar.getByRole('button', { name }).first()).toBeInViewport({ ratio: 1 });
        }
        for (const button of await buttons.all()) {
            await button.focus();
            await expect(button).toBeInViewport();
        }
    });
});

for (const width of [PHONE.width, 1440]) {
    test(`a table's toolbar covers no line of the text at ${width} px`, async ({ page }) => {
        await page.setViewportSize({ width, height: 844 });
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
        await cells.first().waitFor();
        await editor.getByRole('paragraph').last().click();
        await page.keyboard.type('The line under the table');
        await cells.first().click();
        const toolbar = page.getByRole('toolbar', { name: 'Table formatting', exact: true });
        await expect(toolbar).toBeVisible();
        for (const text of ['The line over the table', 'The line under the table']) {
            await expect
                .poll(
                    async () => {
                        const line = (await editor.getByText(text, { exact: true }).boundingBox())!;
                        const box = (await toolbar.boundingBox())!;
                        return box.y >= line.y + line.height || box.y + box.height <= line.y;
                    },
                    { message: text },
                )
                .toBe(true);
        }
    });
}
