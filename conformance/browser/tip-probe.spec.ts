// The lane's own check, deleted before the merge: a click that opens an action's modal as its tooltip opens.
import { webkit } from '@playwright/test';

import { sessionFile, test } from './support';

test.describe('webkit', () => {
    for (const width of [1440]) {
        test(`what an observer leaves undelivered at ${width} px`, async ({ baseURL }) => {
            test.setTimeout(400_000);
            const browser = await webkit.launch();
            const observe = () => {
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
            };
            let found = 0;
            for (let run = 0; run < 60 && found < 4; run += 1) {
                // Each in a context of its own, whose cache is empty.
                const context = await browser.newContext({
                    baseURL,
                    storageState: sessionFile('admin'),
                    viewport: { width, height: 900 },
                    hasTouch: width < 800,
                    reducedMotion: 'reduce',
                    timezoneId: 'UTC',
                    locale: 'en-US',
                });
                await context.addInitScript(observe);
                const tab = await context.newPage();
                await tab.goto('/admin/forge/comments');
                await tab.waitForLoadState('networkidle');
                await tab.waitForTimeout(300);
                const log = await tab.evaluate(() => (window as never as { observed: string[] }).observed);
                const at = log.findIndex((line) => line.includes('!!!'));
                if (at >= 0) {
                    found += 1;
                    console.log(`RUN ${run} at ${width}\n${log.slice(Math.max(0, at - 24), at + 24).join('\n')}`);
                }
                await context.close();
            }
            console.log(`FOUND ${found} at ${width}`);
            await browser.close();
        });
    }
});
