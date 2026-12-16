// The lane's own check, deleted before the merge: a click that opens an action's modal as its tooltip opens.
import { chromium, webkit } from '@playwright/test';

import { expect, records, sessionFile, test } from './support';

for (const type of [webkit, chromium]) {
    test.describe(type.name(), () => {
        test(`a first click on an icon reaches it, ${type.name()}`, async ({ baseURL }) => {
            test.setTimeout(400_000);
            const browser = await type.launch();
            const context = await browser.newContext({
                baseURL,
                storageState: sessionFile(renderer, 'moderator'),
                viewport: { width: 1440, height: 900 },
            });
            const page = await context.newPage();
            const missed: string[] = [];
            for (let run = 0; run < 60; run += 1) {
                await page.goto('/admin/forge/comments');
                await page.waitForLoadState('networkidle');
                const button = records(page.getByRole('table', { name: 'Comments', exact: true }))
                    .first()
                    .getByRole('button', { name: /^(Approve|Mark as spam)/ })
                    .first();
                await button.evaluate((element) => {
                    const seen: string[] = ((window as never as { seen: string[] }).seen = []);
                    const { top, bottom, left, right } = element.getBoundingClientRect();
                    const watch = () => {
                        const tip = document.querySelector('[role="tooltip"][data-open]');
                        const box = tip?.getBoundingClientRect();
                        if (box?.height && box.bottom > top && box.top < bottom && box.right > left && box.left < right)
                            seen.push(`covered by ${box.top}-${box.bottom} of ${top}-${bottom}: ${tip!.textContent}`);
                        requestAnimationFrame(watch);
                    };
                    watch();
                    document.addEventListener(
                        'click',
                        (event) => {
                            event.stopImmediatePropagation();
                            event.preventDefault();
                            seen.push(element.contains(event.target as Node) ? 'hit' : 'lost');
                        },
                        { capture: true },
                    );
                });
                await button.click();
                await page.waitForTimeout(100);
                const seen = await page.evaluate(() => (window as never as { seen: string[] }).seen);
                if (seen.join() !== 'hit') missed.push(`${run}: ${seen.join(' / ') || 'no click'}`);
            }
            await browser.close();
            expect(missed).toEqual([]);
        });
    });
}

test.describe('webkit', () => {
    for (const width of [1440, 390]) {
        test(`what an observer leaves undelivered at ${width} px`, async ({ baseURL }) => {
            test.setTimeout(400_000);
            const browser = await webkit.launch();
            const context = await browser.newContext({
                baseURL,
                storageState: sessionFile(renderer, 'admin'),
                viewport: { width, height: 900 },
                hasTouch: width < 800,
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
            await browser.close();
        });
    }
});
