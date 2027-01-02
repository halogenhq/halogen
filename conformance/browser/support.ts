// What every scenario shares: the browser's errors, a name unique to the test, the renderer of its project, the seeded
// staff's sessions and logins with their second factor, the parts of the panel that the scenarios find by role, and axe.
import { createHmac } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import AxeBuilder from '@axe-core/playwright';
import {
    test as base,
    expect,
    type Browser,
    type BrowserContext,
    type Locator,
    type Page,
    type Route,
} from '@playwright/test';

import { translated, words } from './forge';

export { expect };

// What a page reports as it fails a load: a fetch's or an import's failure, a fetch that WebKit blames on access control,
// or Firefox's of a font. The panel itself reports no part whose import ends with the page that the user leaves.
const FAILED_LOAD =
    /^HttpNetworkError: Network error|Importing a module script failed|error loading dynamically imported module|^TypeError: Load failed|due to access control checks|downloadable font: download failed/;
/** How WebKit and Firefox name a request that the page's end cancels. */
const CANCELLED = ['Load request cancelled', 'NS_BINDING_ABORTED'];

/**
 * The console errors, uncaught exceptions and Vite dev server requests of every context a test opens. The test
 * fails on any of them, apart from those it allows as the ones it causes. WebKit and Firefox cancel the loads of a page
 * that a test leaves while it still loads, and report each as the page's error, which Chromium doesn't; a failed load of
 * a page whose next document is on its way or arrived within a second, or that follows a cancelled one on its page
 * within a second, is that, and not the panel's.
 */
class BrowserErrors {
    readonly messages: string[] = [];
    // The browser's own notice that it delivers the rest of a resize in the next frame. WebKit gives it as an error.
    private readonly allowed = [/^ResizeObserver loop completed with undelivered notifications\.$/];
    private readonly watched = new WeakSet<BrowserContext>();
    private readonly cancelled = new WeakMap<Page, number>();
    private readonly leaving = new WeakSet<Page>();

    watch(context: BrowserContext) {
        if (this.watched.has(context)) return;
        this.watched.add(context);
        const report = (page: Page | null, message: string) => {
            const left =
                page && (this.leaving.has(page) || Date.now() - (this.cancelled.get(page) ?? -Infinity) < 1_000);
            if (!(left && FAILED_LOAD.test(message))) this.messages.push(message);
        };
        if (context.browser()?.browserType().name() !== 'chromium') {
            const watchPage = (page: Page) => {
                page.on('request', (request) => {
                    if (request.isNavigationRequest() && request.frame() === page.mainFrame()) this.leaving.add(page);
                });
                page.on('framenavigated', (frame) => {
                    if (frame === page.mainFrame() && this.leaving.delete(page)) this.cancelled.set(page, Date.now());
                });
                page.on('requestfailed', (request) => {
                    if (CANCELLED.includes(request.failure()?.errorText ?? '')) this.cancelled.set(page, Date.now());
                });
            };
            context.pages().forEach(watchPage);
            context.on('page', watchPage);
        }
        context.on('console', (message) => message.type() === 'error' && report(message.page(), message.text()));
        context.on('weberror', (error) => report(error.page(), error.error().message));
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
 * What the browser logs as Playwright's own scripts reach a frame without `allow-scripts`, such as an email's preview. A
 * test that allows it checks that the frame holds no script of its own.
 */
export const SANDBOXED_FRAME = /^Blocked script execution in 'about:(blank|srcdoc)'/;

/**
 * One blank map tile, which answers the maps' requests for OpenStreetMap's tiles in every context, so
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

// `ssrURL` is the Forge whose pages its server renders, empty when BASE_URL names the run's only one.
export type RendererOptions = { renderer: string; ssrURL: string };

// What the demo builds for each renderer, such as its theme: React's at the root of its build, another's in a directory
// of its own.
export const builtURL = (renderer: string, file: string) =>
    renderer === 'react' ? `/build/${file}` : `/build/${renderer}/${file}`;

export const test = base.extend<{ errors: BrowserErrors; tiles: void; run: string } & RendererOptions>({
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
    // The browser's errors, in the test's own context and in each that it opens. Playwright keeps a context that a test
    // opens with `browser.newContext()` or `browser.newPage()` until the worker ends, where its pages would go on polling
    // and reloading what the later scenarios' writes broadcast, so each closes with its test.
    errors: [
        async ({ browser, context }, use) => {
            const errors = new BrowserErrors();
            const opened: BrowserContext[] = [];
            const watch = (context: BrowserContext) => {
                errors.watch(context);
                opened.push(context);
            };
            errors.watch(context);
            browser.on('context', watch);
            await use(errors);
            browser.off('context', watch);
            const unexpected = errors.unexpected();
            await Promise.all(opened.map((context) => context.close()));
            expect(unexpected, 'the browser logs no error').toEqual([]);
        },
        { auto: true },
    ],
    // A suffix for the records a test creates, so that the scenarios share one seed.
    run: async ({}, use) => use(Date.now().toString(36)),
    // The renderer's ID, which names its bundle's path, `/vendor/halogen-{renderer}/`.
    renderer: ['', { option: true }],
    ssrURL: ['', { option: true }],
});

/** The panel's second step of a login, for staff with a second factor. */
export const CHALLENGE = '/admin/multi-factor-authentication/challenge';

/** The roles of the seeded staff, by the email of the member who first took each, whose password is `password`. */
export const STAFF = {
    admin: 'test@example.com',
    editor: 'editor@example.com',
    author: 'author@example.com',
    contributor: 'contributor@example.com',
    moderator: 'moderator@example.com',
    viewer: 'viewer@example.com',
} as const;

export type Role = keyof typeof STAFF;

// What the run keeps for the server at `baseURL`: the saved sessions, the spent codes and the unspent recovery codes.
// One directory per server, so runs against different Forges from one checkout don't share them.
export const serverState = (baseURL = base.info().project.use.baseURL) =>
    fileURLToPath(new URL(`.auth/${new URL(baseURL!).host.replace(':', '-')}/`, import.meta.url));

export const sessionFile = (role: Role) => join(serverState(), `${role}.json`);

// A fixture for `test.use({ storageState: staff(role) })`: `test.use` runs at load time, outside any test.
export const staff =
    (role: Role) =>
    async ({ baseURL }: { baseURL: string | undefined }, use: (file: string) => Promise<void>) =>
        use(join(serverState(baseURL), `${role}.json`));

/**
 * Loads `role`'s saved session into the context of `page`, whose scenario starts as a guest, on the login page, or
 * changes who it acts as in one browser. It clears what the context kept, its local storage included.
 */
export const signIn = (page: Page, role: Role) => page.context().setStorageState(sessionFile(role));

/** The recovery code that the seed gives the admin, which passes once: the setup project's login spends it. */
export const ADMIN_RECOVERY_CODE = 'forgeadmin-singlecode';

/** The authenticator apps' secrets of the seeded admin and editor, which the seed fixes, in base32. */
export const SECRETS: Record<string, string> = {
    [STAFF.admin]: 'KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO',
    [STAFF.editor]: 'KRUGKICGN5ZGOZJ2EBGWS3TIEBHGO6LO',
};

// The language that the seeded admin and editor read the panel in, their profile and their confirm page among it.
const LANGUAGES: Partial<Record<Role, string>> = { admin: 'en', editor: 'vi' };

/** The bytes that the base32 text `secret` (RFC 4648, without padding) spells. */
function base32(secret: string) {
    const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bits = [...secret.replace(/=+$/, '').toUpperCase()]
        .map((char) => alphabet.indexOf(char).toString(2).padStart(5, '0'))
        .join('');
    return Buffer.from(bits.match(/.{8}/g)!.map((byte) => parseInt(byte, 2)));
}

// The 30-second period that `time` falls in, which counts an authenticator app's codes.
const period = (time = Date.now()) => Math.floor(time / 30_000);

// RFC 6238: SHA-1, 30 seconds, six digits.
function authenticationCode(secret: string, step: number) {
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(step));
    const hash = createHmac('sha1', base32(secret)).update(counter).digest();
    const offset = hash[hash.length - 1] & 0xf;
    return ((hash.readUInt32BE(offset) & 0x7fffffff) % 1_000_000).toString().padStart(6, '0');
}

// What the run keeps in `file` by key. It lives in a file because Playwright starts a new worker after a failed test;
// the setup project clears it on the run's fresh seed.
function readKept<T>(file: string): Record<string, T> {
    try {
        return JSON.parse(readFileSync(file, 'utf8'));
    } catch {
        return {};
    }
}

function keep(file: string, key: string, value: unknown) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify({ ...readKept(file), [key]: value }));
}

// The last step each secret spent on the server, which takes a code once and then only a later one.
const spentCodes = () => join(serverState(), 'codes.json');

// The Forges take the codes of the current step and the steps on either side. This takes the earliest unspent one,
// skipping the previous step in the last 5 s, since the request may land in the next period. A run spends at most two
// codes of a secret in a period, since the logins and confirmations that don't test the code take recovery codes, so
// one is always left.
export function appCode(secret: string) {
    const file = spentCodes();
    const spent = readKept<number>(file)[secret] ?? -Infinity;
    const now = period();
    const closing = Date.now() % 30_000 > 25_000;
    const step = [now - 1, now, now + 1].find((step) => step > spent && !(closing && step < now));
    if (step === undefined) {
        throw new Error('Every code of the period is spent: use `enterRecoveryCode` where the code is untested.');
    }
    keep(file, secret, step);
    return authenticationCode(secret, step);
}

/**
 * Answers the challenge that the browser is on with a code of `email`'s authenticator app, as the seeded admin and
 * editor do, which the field sends as its last digit is in. The field is named `label` in the browser's language.
 */
export async function passChallenge(page: Page, email: string = STAFF.admin, label = 'Code') {
    const secret = SECRETS[email];
    if (!secret) throw new Error(`${email} has no authenticator app in the seed`);
    await page.waitForURL(CHALLENGE);
    await page.getByLabel(label, { exact: true }).fill(appCode(secret));
    await page.waitForURL((url) => url.pathname !== CHALLENGE);
}

// The recovery codes of the admin and the editor that no login has spent yet.
const unspentRecoveryCodes = () => join(serverState(), 'recovery-codes.json');

/**
 * Replaces the recovery codes of `role`, whose session `page` is in, on their profile, and keeps the set that it shows
 * once for the run's logins. A session that hasn't confirmed it's them lately goes through the confirm page first, with
 * their app's code.
 */
export async function replaceRecoveryCodes(page: Page, role: Role) {
    const t = words(LANGUAGES[role]!);
    const regenerate = t['auth.multi_factor.recovery_codes.regenerate'];
    const ask = async () => {
        await page.goto('/admin/forge/profile');
        await page.getByRole('button', { name: regenerate, exact: true }).click();
        await page.getByRole('alertdialog').getByRole('button', { name: regenerate, exact: true }).click();
    };
    const shown = page.getByRole('dialog', { name: t['auth.multi_factor.recovery_codes.title'] });
    const code = page.getByLabel(t['auth.multi_factor.code'], { exact: true });
    await ask();
    await shown.or(code).first().waitFor();
    if (await code.isVisible()) {
        await code.fill(appCode(SECRETS[STAFF[role]]));
        await page.waitForURL('/admin/forge/profile');
        await ask();
        await shown.waitFor();
    }
    const codes = await shown.getByRole('listitem').allTextContents();
    await shown.getByRole('button', { name: t['auth.multi_factor.recovery_codes.saved'], exact: true }).click();
    await expect(shown).toBeHidden();
    keep(unspentRecoveryCodes(), role, codes);
}

/**
 * One of `role`'s recovery codes that no login has spent, which passes without waiting for their app's next period.
 * When the set runs out, `role`'s saved session, which confirmed it's them as the setup project made the first set,
 * replaces it in a context of its own.
 */
async function recoveryCode(page: Page, role: Role) {
    if (!readKept<string[]>(unspentRecoveryCodes())[role]?.length) {
        const browser = page.context().browser()!;
        const context = await browser.newContext({ storageState: sessionFile(role) });
        await replaceRecoveryCodes(await context.newPage(), role);
        await context.close();
        // The page was drawn when the user had no code left, without the button that asks for one.
        await page.reload();
    }
    const [code, ...unspent] = readKept<string[]>(unspentRecoveryCodes())[role];
    keep(unspentRecoveryCodes(), role, unspent);
    return code;
}

/**
 * Answers the challenge or the confirm page that `page` is on with one of `role`'s recovery codes, for a scenario that
 * doesn't test their app's code. The page is in `language`.
 */
export async function enterRecoveryCode(page: Page, role: Role, language = 'en') {
    const t = words(language);
    const code = await recoveryCode(page, role);
    await page.getByRole('button', { name: t['auth.multi_factor.challenge.use_recovery_code'], exact: true }).click();
    const field = page.getByLabel(t['auth.multi_factor.recovery_code'], { exact: true });
    await field.fill(code);
    await field.press('Enter');
}

/** Waits for the dashboard that the page is on to be drawn and its deferred requests to end. */
export async function dashboardReady(page: Page) {
    await page.getByRole('main').waitFor();
    // Navigating away during a dashboard reload can leave the session locked until its lease expires.
    await page.waitForLoadState('networkidle');
}

// Holds the requests that `url` matches until the returned function releases them, as a throttled network would.
export async function hold(page: Page, url: string | RegExp) {
    let release!: () => void;
    const released = new Promise<void>((resolve) => (release = resolve));
    await page.route(url, async (route: Route) => {
        await released;
        await route.continue();
    });
    return release;
}

/**
 * Opens the dashboard and returns once the renderer has drawn it, whose layout listens for the panel's keyboard
 * shortcuts: the document loads before the page's chunk does.
 */
export async function openDashboard(page: Page) {
    await page.goto('/admin/forge');
    await dashboardReady(page);
}

/** The dashboard in a browser of its own, with the session of the seeded staff member who has `role`. */
export async function staffPage(browser: Browser, role: Role) {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

/**
 * Chooses the user's language on their profile and saves it with the Save button of the profile's language, `save`,
 * then waits for the profile to come back in the chosen one, whose Save button reads `saved`: a visit that started
 * before the save had answered would cancel it, or find the language they had.
 */
export async function chooseLanguage(page: Page, language: string, save: string, saved: string) {
    await page.goto('/admin/forge/profile');
    // The form under it, which changes the password, has a button of the same name.
    const profile = page.locator('form').filter({ has: page.getByRole('radio', { name: language }) });
    await profile.getByRole('radio', { name: language }).check();
    await profile.getByRole('button', { name: save, exact: true }).click();
    await profile.getByRole('button', { name: saved, exact: true }).waitFor();
}

/** Saves the page's edit form with its button, which `label` names, and waits for the edit page it lands back on. */
export async function saveForm(page: Page, label = 'Save changes') {
    const edit = page.url().split('?')[0];
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: label, exact: true }).click();
    await landed;
}

const COMMENT_FORM = {
    en: {
        post: 'Post',
        name: 'Author name',
        email: 'Author email',
        body: 'Body',
        status: 'Status',
        pending: 'Pending',
        create: 'Create',
    },
    vi: {
        post: 'Bài viết',
        name: 'Tên người bình luận',
        email: 'Email người bình luận',
        body: 'Nội dung',
        status: 'Trạng thái',
        pending: 'Đang chờ',
        create: 'Tạo',
    },
};

/** Files a pending comment from `name` on a seeded post, in the user's `language`, which leads to its edit page. */
export async function filePending(
    page: Page,
    name: string,
    language: keyof typeof COMMENT_FORM,
    body = 'Thanks for the write-up.',
) {
    const label = COMMENT_FORM[language];
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: label.post, exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel(label.name, { exact: true }).fill(name);
    await page.getByLabel(label.email, { exact: true }).fill('reader@example.net');
    await page.getByLabel(label.body, { exact: true }).fill(body);
    await page.getByRole('combobox', { name: label.status, exact: true }).click();
    await page.getByRole('option', { name: label.pending, exact: true }).click();
    await page.getByRole('button', { name: label.create, exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
}

/** The links that match `pattern` in the emails that the server's log holds, oldest first. */
export function emailedLinks(pattern: RegExp) {
    const log = readFileSync(process.env.SERVER_LOG!, 'utf8').replace(/\x1b\[[0-9;]*m/g, '');
    return [...log.matchAll(pattern)].map((match) => match[0].replaceAll('&amp;', '&'));
}

/** Waits for an emailed link that matches `pattern`, past the first `count`. */
export async function nextLink(pattern: RegExp, count = 0) {
    await expect
        .poll(() => emailedLinks(pattern).length, { message: `a new link in ${process.env.SERVER_LOG}` })
        .toBeGreaterThan(count);
    return emailedLinks(pattern).at(-1)!;
}

/** The document `html` with its page object as `change` returns it. */
export const withPage = (html: string, change: (json: string) => string) =>
    html.replace(
        /(<script data-page="app"[^>]*>)([\s\S]*?)(<\/script>)/,
        (_, open: string, json: string, close: string) => open + change(json).replaceAll('<', '\\u003c') + close,
    );

type Props = Record<string, unknown>;

/** Changes the props of each page and partial reload that the panel answers. */
export async function changeProps(page: Page, change: (props: Props) => void) {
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

/** Fills the login form with `email` and `password` and sends it, without waiting for where it leads. */
export async function submitLogin(page: Page, email: string, password = 'password') {
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
}

/**
 * Logs `role` in through the login form, the admin and the editor with one of their recovery codes, and returns on the
 * drawn dashboard. It keeps nothing: a scenario that ends its session, or that tests the login, logs in this way in a
 * context of its own, so that the sessions that the setup project saved outlive it.
 */
export async function logInThroughForm(page: Page, role: Role) {
    await submitLogin(page, STAFF[role]);
    if (SECRETS[STAFF[role]]) {
        await page.waitForURL(CHALLENGE);
        await enterRecoveryCode(page, role);
    }
    await page.waitForURL('/admin/forge');
    await dashboardReady(page);
}

// As `Panel::density(Density::Compact)` has the shell do: the shell's root, the app's, the auth pages' or the error
// page's, carries the panel's density, and a table's own density, inside it, stays.
export function compactDensity(page: Page) {
    return page.addInitScript(() => {
        const compact = () => {
            for (const root of document.querySelectorAll('[data-halogen-density="comfortable"]')) {
                if (!root.parentElement?.closest('[data-halogen-density]')) {
                    root.setAttribute('data-halogen-density', 'compact');
                }
            }
        };
        new MutationObserver(compact).observe(document, {
            subtree: true,
            childList: true,
            attributeFilter: ['data-halogen-density'],
        });
    });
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
        .filter({ has: cellsOf(table.page()).nth(1) });

// A row's cells in order, the one with the record's title, which heads the row, among them.
export const cellsOf = (row: Locator | Page) => row.getByRole('cell').or(row.getByRole('gridcell')).or(row.getByRole('rowheader'));

// Runs a worded action of a table's row, which the row's menu holds where the table lacks the room for its words.
export async function runRowAction(row: Locator, name: string) {
    const worded = row.getByRole('button', { name, exact: true });
    const menu = row.getByRole('button', { name: 'Open actions' });
    await worded.or(menu).first().waitFor();
    if (await worded.isVisible()) {
        try {
            return await worded.click({ timeout: 10_000 });
        } catch (error) {
            // The words fold into the menu as the table's box narrows.
            if (await worded.isVisible()) throw error;
        }
    }
    await menu.click();
    await row.page().getByRole('menuitem', { name, exact: true }).click();
}

// A record's checkbox, which is named after it, apart from the page's.
export const SELECT_RECORD = /^Select (?!page$)/;

// Every header of the head, a group's heading among them. A grouped head puts the columns outside a group in its first
// row, across both rows, and a group's columns in the second, so this order isn't the cells'; `columnIndex` gives that.
export const columnHeaders = (table: Locator) => table.getByRole('rowgroup').first().getByRole('columnheader');

// The place of the column headed `label` among a row's cells, or -1, from the head's slots as the table lays them out:
// each header fills the slots it spans, and the last row's slots hold the columns in order.
export const columnIndex = (table: Locator, label: string) =>
    table
        .getByRole('rowgroup')
        .first()
        .evaluate((head, label) => {
            const slots: HTMLTableCellElement[][] = [];
            for (const [y, row] of Array.from(head.querySelectorAll('tr')).entries()) {
                let x = 0;
                for (const cell of Array.from(row.cells)) {
                    while (slots[y]?.[x]) x += 1;
                    for (let down = 0; down < cell.rowSpan; down += 1) {
                        for (let across = 0; across < cell.colSpan; across += 1) {
                            (slots[y + down] ??= [])[x + across] = cell;
                        }
                    }
                    x += cell.colSpan;
                }
            }
            // A sorted column's place among the sorts follows its label.
            return (slots.at(-1) ?? []).findIndex((cell) => cell.innerText.split('\n')[0].trim() === label);
        }, label);

// The day of the seed's next meetup, "WebAssembly beyond the browser", six days ahead at 18:00 in Hanoi, which is 11:00
// UTC on the same day. The run may pass midnight after its seed. In a month's last days it falls in the month after, whose agenda an address without a date
// doesn't show.
export const nextMeetup = () => new Date(Date.parse(process.env.SEEDED_AT!) + 6 * 86_400_000).toISOString().slice(0, 10);

/**
 * The cards of the list named `name`, which shows its records as cards below `sm`, and at every width when its table
 * has a columns layout.
 */
export const cards = (page: Page, name: string) => page.getByRole('list', { name, exact: true }).getByRole('listitem');

// The seed gives each of the first three published posts, post 1 among them, an old link: its own with `-first-look`.
export const headlineNotice = (page: Page, withOldLinks = true) =>
    page.getByText(
        withOldLinks
            ? /^Renamed posts keep their old \/read\/ links\. This post's old links lead here: \/read\/forge\/[a-z0-9-]+-first-look\.$/
            : /^Renamed posts keep their old \/read\/ links\./,
    );

// Opens `path` in a right-to-left language. The Forge has none, so its English messages take the direction of one.
export async function gotoRightToLeft(page: Page, path: string) {
    await page.route(
        ({ pathname }) => pathname.endsWith('/lang/en.js'),
        async (route) => {
            const response = await route.fetch();
            const messages = (await response.text()).replace(/("layout\.direction"\s*:\s*)"ltr"/, '$1"rtl"');
            await route.fulfill({ response, body: messages });
        },
    );
    await page.goto(path);
    // The server writes the document's direction from the same message.
    await page.evaluate(() => {
        document.documentElement.dir = 'rtl';
    });
}

/**
 * Runs axe against WCAG 2.2 A and AA on `name`, and expects no violation of any impact, apart from the `disabled`
 * rules, which another check of the suite holds the page to.
 */
export async function audit(page: Page, name: string, disabled: string[] = []) {
    await page.waitForLoadState('networkidle');
    // A button that a visit just enabled fades in, and axe would measure its contrast halfway.
    await page.evaluate(() =>
        Promise.all(
            document
                .getAnimations()
                // A UI SDK sheet's scroll-driven animations follow its scroll and never finish, and a paused one,
                // as a popup's viewport holds, never ends on its own.
                .filter(
                    (animation) =>
                        animation.timeline === document.timeline &&
                        animation.playState !== 'paused' &&
                        animation.effect?.getComputedTiming().endTime !== Infinity,
                )
                .map((animation) => animation.finished.catch(() => {})),
        ),
    );
    const { violations } = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'])
        .disableRules(disabled)
        .analyze();
    const found: string[] = [];
    for (const { id, impact, nodes } of violations) {
        const targets = nodes.map((node) => node.target.join(' '));
        const broken = id === 'target-size' ? await uncovered(page, targets) : targets;
        if (broken.length > 0) found.push(`${id} (${impact}): ${broken.join(', ')}`);
    }
    expect(found, `axe finds no violation on ${name}`).toEqual([]);
}

/**
 * Those of `targets`, selectors, that no pinned cell of their row covers in part: axe measures the part that shows,
 * while the table scrolls the rest into view.
 */
function uncovered(page: Page, targets: string[]) {
    return page.evaluate(
        (targets) =>
            targets.filter((target) => {
                const element = document.querySelector(target)!;
                const own = element.getBoundingClientRect();
                const pinned = element.closest('tr')?.querySelectorAll(':scope > [data-pinned]') ?? [];
                return ![...pinned].some((cell) => {
                    const { left, right } = cell.getBoundingClientRect();
                    return !cell.contains(element) && left < own.right && own.left < right;
                });
            }),
        targets,
    );
}

type Question = { ask: string; steps: { say?: string; one?: string; count?: string }[] };

/**
 * The Forge's scripted provider: its questions and its words in English, which it answers in the user's language.
 */
export const script = JSON.parse(
    readFileSync(fileURLToPath(new URL('../assistant/script.json', import.meta.url)), 'utf8'),
) as { questions: Question[]; otherwise: string; otherwiseNone: string; failed: Record<string, string> };

/** The closing words of the script's `question` in `locale`, with each `{n/pointer}` filled from `values`. */
export function closing(question: string, locale: string, values: Record<string, string | number> = {}) {
    const asked = script.questions.find((each) => each.ask === question);
    const step = asked?.steps.findLast((each) => each.say && !('calls' in each));
    if (!step?.say) throw new Error(`The script has no closing words for "${question}".`);
    let words = translated(locale, step.say);
    // A counted step's words take the plural form of its count, which stands for `:count` in them.
    if (step.count) {
        const count = values[step.count.slice(1, -1)];
        if (locale === 'en' && step.one && Number(count) === 1) words = step.one;
        words = words.replace(':count', count === undefined ? step.count : String(count));
    }
    return words.replace(/\{(\d+\/[^}]+)\}/g, (place, pointer: string) => String(values[pointer] ?? place));
}

/** The closing words of the script's `question` in `locale`, whatever the values in their places. */
export function closingPattern(question: string, locale: string) {
    const parts = closing(question, locale).split(/\{\d+\/[^}]+\}/);
    return new RegExp(parts.map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('.+?'));
}

/**
 * Opens the assistant from the top bar, in the panel's words: beside the page, a region, or over it on a phone, a
 * dialog.
 */
export async function openAssistant(page: Page, said: Record<string, string>, role: 'region' | 'dialog' = 'region') {
    await page.getByRole('button', { name: said['assistant.open'], exact: true }).click();
    const panel = page.getByRole(role, { name: said['assistant.title'], exact: true });
    await expect(panel).toBeVisible();
    return panel;
}

/** The assistant's answers in `panel`, each under its heading. */
export const answers = (panel: Locator, said: Record<string, string>) =>
    panel
        .getByRole('article')
        .filter({ has: panel.page().getByRole('heading', { name: said['assistant.title'], exact: true }) });

/** Sends `question` from the composer and returns its answer once the run has written it. */
export async function ask(panel: Locator, said: Record<string, string>, question: string) {
    const before = await answers(panel, said).count();
    const composer = panel.getByRole('textbox', { name: said['assistant.composer.label'], exact: true });
    await composer.fill(question);
    await composer.press('Enter');
    await expect(answers(panel, said)).toHaveCount(before + 1);
    await expect(panel.getByRole('button', { name: said['assistant.stop'], exact: true })).toHaveCount(0);
    return answers(panel, said).last();
}

// A 1×1 PNG.
export const PNG = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
    'base64',
);

/**
 * Pastes the PNG `name` into `target`, with the `text` that the clipboard holds beside it by type, or drops it at
 * `place`, as the events that a page gets from the system, which Playwright can't ask for a file.
 */
export const giveImage = (
    target: Locator,
    name: string,
    { text = {}, place }: { text?: Record<string, string>; place?: { x: number; y: number } } = {},
) =>
    target.evaluate(
        (element, { name, text, place, bytes }) => {
            const data = new DataTransfer();
            for (const [type, value] of Object.entries(text)) data.setData(type, value);
            data.items.add(new File([new Uint8Array(bytes)], name, { type: 'image/png' }));
            const init = { bubbles: true, cancelable: true };
            if (!place) return element.dispatchEvent(new ClipboardEvent('paste', { ...init, clipboardData: data }));
            const at = { ...init, clientX: place.x, clientY: place.y, dataTransfer: data };
            for (const type of ['dragenter', 'dragover', 'drop']) element.dispatchEvent(new DragEvent(type, at));
        },
        { name, text, place, bytes: [...PNG] },
    );
