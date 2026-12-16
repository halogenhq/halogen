// The lane's own check, deleted before the merge: a click that opens an action's modal as its tooltip opens.
import { expect, records, signIn, test } from './support';

for (const browserName of ['webkit', 'chromium'] as const) {
    test.describe(browserName, () => {
        test.use({ browserName, viewport: { width: 1440, height: 900 } });

        test(`a first click on an icon opens its modal, ${browserName}`, async ({ page }) => {
            test.setTimeout(300_000);
            await signIn(page, 'moderator');
            const missed: number[] = [];
            for (let run = 0; run < 60; run += 1) {
                await page.goto('/admin/forge/comments');
                await page.waitForLoadState('networkidle');
                await records(page.getByRole('table', { name: 'Comments', exact: true }))
                    .first()
                    .locator('[data-halogen-button="icon"]')
                    .first()
                    .click();
                await page
                    .getByRole('dialog')
                    .waitFor({ timeout: 2_000 })
                    .catch(() => missed.push(run));
            }
            expect(missed).toEqual([]);
        });
    });
}

test.describe('webkit', () => {
    test.use({ browserName: 'webkit' });

    for (const width of [1440, 390]) {
        test(`what an observer leaves undelivered at ${width} px`, async ({ browser, page }) => {
            test.setTimeout(400_000);
            await signIn(page, 'admin');
            const context = await browser.newContext({
                storageState: await page.context().storageState(),
                viewport: { width, height: 900 },
                hasTouch: width < 800,
                baseURL: new URL(page.url()).origin,
            });
            await context.addInitScript(() => {
                const log: string[] = ((window as never as { observed: string[] }).observed = []);
                const name = (element: Element) => {
                    let depth = 0;
                    for (let at: Element | null = element; at; at = at.parentElement) depth += 1;
                    const { width, height } = element.getBoundingClientRect();
                    return `${element.tagName}[${element.getAttribute('data-slot') ?? element.className.toString().slice(0, 50)}]@${depth} ${width.toFixed(2)}x${height.toFixed(2)}`;
                };
                const Native = window.ResizeObserver;
                let count = 0;
                window.ResizeObserver = class extends Native {
                    constructor(callback: ResizeObserverCallback) {
                        const id = (count += 1);
                        const from = (new Error().stack ?? '').split('\n').slice(1, 4).join(' < ').replaceAll(location.origin, '');
                        super((entries, observer) => {
                            log.push(`${performance.now().toFixed(1)} #${id} ${entries.map((entry) => name(entry.target)).join(' | ').slice(0, 600)} {${from.slice(0, 200)}}`);
                            callback(entries, observer);
                            log.push(`   after #${id} ${entries.map((entry) => name(entry.target)).join(' | ').slice(0, 600)}`);
                        });
                    }
                };
                window.addEventListener('error', (event) => log.push(`${performance.now().toFixed(1)} !!! ${event.message}`));
            });
            let found = 0;
            for (let run = 0; run < 40 && found < 3; run += 1) {
                const tab = await context.newPage();
                await tab.goto('/admin/forge/comments');
                await tab.waitForLoadState('networkidle');
                if (width === 1440) {
                    await tab.setViewportSize({ width, height: 1600 });
                    await tab.waitForLoadState('networkidle');
                }
                const log = await tab.evaluate(() => (window as never as { observed: string[] }).observed);
                const at = log.findIndex((line) => line.includes('!!!'));
                if (at >= 0) {
                    found += 1;
                    console.log(`RUN ${run} at ${width}\n${log.slice(Math.max(0, at - 24), at + 24).join('\n')}`);
                }
                await tab.close();
            }
            console.log(`FOUND ${found} at ${width}`);
            await context.close();
        });
    }
});
