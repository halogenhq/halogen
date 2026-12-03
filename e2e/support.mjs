// What every scenario shares: the browser, the checks, the seeded staff's login, axe, and a name unique to the run.
//
// playwright-core is not a dependency of the repo: install it in a scratch directory and name it in PLAYWRIGHT_CORE.
// The scenarios use the Chromium in Playwright's cache unless CHROMIUM names an executable. axe-core is read from
// `packages/react/node_modules` (`npm ci` there) unless AXE_CORE names `axe.min.js`.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? 'playwright-core');

export const base = process.env.BASE_URL ?? 'http://127.0.0.1:8001';

/** A suffix unique to the run, for the records a scenario creates, so that the scenarios share one seed. */
export const run = Date.now().toString(36);

function chromiumPath() {
    if (process.env.CHROMIUM) return process.env.CHROMIUM;
    const cache = join(homedir(), 'Library/Caches/ms-playwright');
    const dir = readdirSync(cache).find((name) => /^chromium-\d+$/.test(name));
    if (!dir) throw new Error(`No Chromium in ${cache}; set CHROMIUM`);
    return process.platform === 'darwin'
        ? join(cache, dir, 'chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing')
        : join(cache, dir, 'chrome-linux64/chrome');
}

export function launch() {
    return chromium.launch({ executablePath: chromiumPath() });
}

export function check(condition, message) {
    if (!condition) throw new Error(`Failed: ${message}`);
    console.log(`ok - ${message}`);
}

/** Collects the page's console errors and uncaught exceptions into `errors`. */
export function watch(page, errors) {
    page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
    page.on('pageerror', (error) => errors.push(error.message));
    return page;
}

export function checkNoErrors(errors) {
    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
}

/**
 * Logs in as the seeded staff member whose email is `email`: `test@example.com` is the admin, and `editor@`,
 * `author@`, `contributor@`, `moderator@` and `viewer@example.com` have the other roles. All use `password`.
 */
export async function logIn(page, email = 'test@example.com') {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);
}

const axePath = () =>
    process.env.AXE_CORE ??
    createRequire(new URL('../../../packages/react/package.json', import.meta.url)).resolve('axe-core/axe.min.js');

/** Runs axe against WCAG 2.2 A and AA, and checks that it finds nothing serious or critical. */
export async function audit(page, name) {
    await page.waitForLoadState('networkidle');
    // A button that a visit just enabled fades in, and axe would measure its contrast halfway.
    await page.evaluate(() =>
        Promise.all(
            document
                .getAnimations()
                .filter((animation) => animation.effect?.getComputedTiming().endTime !== Infinity)
                .map((animation) => animation.finished.catch(() => {})),
        ),
    );
    if (!(await page.evaluate(() => 'axe' in window))) await page.addScriptTag({ path: axePath() });
    const violations = await page.evaluate(async () => {
        const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'];
        const { violations } = await window.axe.run(document, { runOnly: { type: 'tag', values: tags } });
        return violations
            .filter((violation) => violation.impact === 'serious' || violation.impact === 'critical')
            .map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(' ')).join(', ')}`);
    });
    check(
        violations.length === 0,
        `axe finds no serious violation on ${name}${violations.length ? `:\n  ${violations.join('\n  ')}` : ''}`,
    );
}
