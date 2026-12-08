// What every scenario shares: the browser's errors, a name unique to the test, the renderer of its project, the seeded
// staff's login, the parts of the panel that the scenarios find by role, and axe.
import AxeBuilder from '@axe-core/playwright';
import { test as base, expect, type BrowserContext, type Locator, type Page } from '@playwright/test';

export { expect };

/**
 * The console errors, uncaught exceptions and Vite dev server requests of every context a test opens. The test
 * fails on any of them, apart from those it allows as the ones it causes.
 */
export class BrowserErrors {
    readonly messages: string[] = [];
    private readonly allowed: RegExp[] = [];
    private readonly watched = new WeakSet<BrowserContext>();

    watch(context: BrowserContext) {
        if (this.watched.has(context)) return;
        this.watched.add(context);
        context.on('console', (message) => message.type() === 'error' && this.messages.push(message.text()));
        context.on('weberror', (error) => this.messages.push(error.error().message));
        context.on('request', (request) => {
            if (/:517\d\//.test(request.url())) this.messages.push(`a request to a Vite dev server: ${request.url()}`);
        });
    }

    /** Allows the errors that match `pattern`, which the test causes on purpose. */
    allow(pattern: RegExp) {
        this.allowed.push(pattern);
    }

    unexpected() {
        return this.messages.filter((message) => !this.allowed.some((pattern) => pattern.test(message)));
    }
}

/**
 * One blank map tile, which answers the venue map picker's requests for OpenStreetMap's tiles in every context, so
 * that no scenario reaches the network and every screenshot of the map is the same.
 */
const BLANK_TILE = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=',
    'base64',
);

const blankTiles = (context: BrowserContext) =>
    context.route('https://tile.openstreetmap.org/**', (route) =>
        route.fulfill({ contentType: 'image/png', body: BLANK_TILE }),
    );

export const test = base.extend<{ errors: BrowserErrors; tiles: void; run: string; renderer: string }>({
    tiles: [
        async ({ browser, context }, use) => {
            const route = (context: BrowserContext) => void blankTiles(context);
            await blankTiles(context);
            browser.on('context', route);
            await use();
            browser.off('context', route);
        },
        { auto: true },
    ],
    errors: [
        async ({ browser, context }, use) => {
            const errors = new BrowserErrors();
            const watch = (context: BrowserContext) => errors.watch(context);
            errors.watch(context);
            browser.on('context', watch);
            await use(errors);
            browser.off('context', watch);
            expect(errors.unexpected(), 'the browser logs no error').toEqual([]);
        },
        { auto: true },
    ],
    // A suffix for the records a test creates, so that the scenarios share one seed.
    run: async ({}, use) => use(Date.now().toString(36)),
    // The ID of the renderer that draws the panel, which names the test's project and the renderer's bundle path,
    // `/vendor/halogen-{renderer}/`.
    renderer: async ({}, use, testInfo) => use(testInfo.project.name),
});

/**
 * Logs in as the seeded staff member whose email is `email`: `test@example.com` is the admin, and `editor@`,
 * `author@`, `contributor@`, `moderator@` and `viewer@example.com` have the other roles. All use `password`.
 */
export async function logIn(page: Page, email = 'test@example.com') {
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL('/admin');
}

/** The sidebar's navigation, in the panel's language. */
export const navigation = (page: Page, name = 'Navigation') => page.getByRole('navigation', { name });

/**
 * The toast that shows `text`, in the panel's region of toasts, named in its language, apart from the live region that
 * reads each toast out again.
 */
export const toast = (page: Page, text: string | RegExp, region = 'Notifications') =>
    page.getByRole('region', { name: region }).getByRole('listitem').filter({ hasText: text });

/**
 * The rows of `table`'s records, in its body. A record's row has a cell for each column, where the row that says the
 * table has none has one cell across them all.
 */
export const records = (table: Locator) =>
    table
        .getByRole('rowgroup')
        .nth(1)
        .getByRole('row')
        .filter({ has: table.page().getByRole('cell').nth(1) });

/**
 * The headers of `table`'s columns, in its head's last row, which sits under the row that heads its groups of columns.
 */
export const columnHeaders = (table: Locator) =>
    table.getByRole('rowgroup').first().getByRole('row').last().getByRole('columnheader');

/**
 * The cards of the list named `name`, which shows its records as cards below `sm`, and at every width when its table
 * has a columns layout.
 */
export const cards = (page: Page, name: string) =>
    page.getByRole('list', { name, exact: true }).getByRole('listitem');

/** Runs axe against WCAG 2.2 A and AA on `name`, and expects nothing serious or critical. */
export async function audit(page: Page, name: string) {
    await page.waitForLoadState('networkidle');
    // A button that a visit just enabled fades in, and axe would measure its contrast halfway.
    await page.evaluate(() =>
        Promise.all(
            document
                .getAnimations()
                // A UI SDK sheet's scroll-driven animations follow its scroll and never finish.
                .filter(
                    (animation) =>
                        animation.timeline === document.timeline &&
                        animation.effect?.getComputedTiming().endTime !== Infinity,
                )
                .map((animation) => animation.finished.catch(() => {})),
        ),
    );
    const { violations } = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'])
        .analyze();
    const serious = violations
        .filter((violation) => violation.impact === 'serious' || violation.impact === 'critical')
        .map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(' ')).join(', ')}`);
    expect(serious, `axe finds no serious violation on ${name}`).toEqual([]);
}
