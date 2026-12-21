// How the trace measures a page and an interaction, each from a documented API: the requests and their bytes from
// Resource Timing, the milliseconds from Paint Timing, Long Tasks, Layout Instability and Event Timing, the main
// thread's time from the DevTools protocol's `Performance.getMetrics`, and the rounds by holding the page's requests
// through its Fetch domain.
import { expect, type CDPSession, type Locator, type Page } from '@playwright/test';

// `shown` is the round trips, one after another, until a page's content has painted, `usable` those until that
// content takes input and `complete` those until the page stops asking; `requests` and `kB` are those that the server
// answers, with their headers. A repeat load has the files of the first in the browser's cache.
export type Counts = { shown: number; usable: number; complete: number; requests: number; kB: number };

export type PageLoad = {
    page: string;
    load: 'cold' | 'repeat';
    renderedBy: 'browser' | 'server';
    counts: Counts;
    milliseconds: Milliseconds;
    layoutShift: number;
    // What each round let go, so that a round more says which request waits for which.
    rounds: string[][];
};

type Milliseconds = {
    firstPaint: number;
    shown: number;
    usable: number;
    lastResponse: number;
    longTasks: number[];
};

export type Interaction = {
    action: string;
    // How many times slower the processor runs than the machine's.
    slowdown: number;
    times: number;
    // Event Timing's, to the next paint, of those that took 16 ms or more. Absent where no event starts the action.
    durations?: number[];
    mainThread: number;
};

declare global {
    interface Window {
        observed: {
            longTasks: number[];
            layoutShift: number;
            events: { interaction: number; duration: number }[];
        };
    }
}

// Past the gaps that the page leaves between its own requests, such as the socket's handshake before the channels'
// authorizations, at the slowest that the trace runs it.
const QUIET = 2_000;

// How many times the browser slows the processor, for a device slower than the machine that runs the trace.
const SLOWDOWN = 4;

// No page takes this many, so one that never stops asking, such as a poll, fails rather than runs on.
const MOST_ROUNDS = 30;

// The requests of a page by the protocol's network ID: those on their way, and those held before they leave.
class Traffic {
    private readonly running = new Set<string>();
    private readonly held = new Map<string, { requestId: string; name: string }>();
    private changed = performance.now();

    private constructor(readonly client: CDPSession) {}

    static async of(page: Page): Promise<Traffic> {
        const traffic = new Traffic(await page.context().newCDPSession(page));
        await traffic.follow();
        return traffic;
    }

    private async follow() {
        const ended = ({ requestId }: { requestId: string }) => {
            this.running.delete(requestId);
            this.held.delete(requestId);
            this.changed = performance.now();
        };
        this.client.on('Network.requestWillBeSent', ({ requestId }) => {
            if (!this.held.has(requestId)) this.running.add(requestId);
            this.changed = performance.now();
        });
        this.client.on('Network.loadingFinished', ended);
        this.client.on('Network.loadingFailed', ended);
        this.client.on('Fetch.requestPaused', ({ requestId, networkId = requestId, request }) => {
            this.running.delete(networkId);
            this.held.set(networkId, { requestId, name: nameOf(request) });
            this.changed = performance.now();
        });
        await this.client.send('Network.enable');
    }

    get holds() {
        return this.held.size > 0;
    }

    // Holds every request, or the document's and the scripts' own alone.
    async hold(only?: 'data') {
        const types = ['Document', 'XHR', 'Fetch'] as const;
        await this.client.send('Fetch.enable', only && { patterns: types.map((resourceType) => ({ resourceType })) });
    }

    // Returns the names of what it lets go.
    async release(): Promise<string[]> {
        const held = [...this.held];
        this.held.clear();
        this.changed = performance.now();
        for (const [networkId, { requestId }] of held) if (networkId !== requestId) this.running.add(networkId);
        await Promise.all(held.map(([, { requestId }]) => this.client.send('Fetch.continueRequest', { requestId })));
        return held.map(([, { name }]) => name);
    }

    async quiet() {
        await expect
            .poll(() => this.running.size === 0 && performance.now() - this.changed > QUIET, {
                message: 'the page stops asking the server',
                intervals: [100],
                timeout: 60_000,
            })
            .toBe(true);
    }
}

// Such as `GET /admin/forge/posts?page=2 records,can`, with the props that a partial reload asks for.
function nameOf({ method, url, headers }: { method: string; url: string; headers: Record<string, string> }) {
    const { pathname, search } = new URL(url);
    return [method, pathname + search, headers['X-Inertia-Partial-Data']].filter(Boolean).join(' ');
}

// A page that the server rendered keeps its content inert until the browser has taken it over.
const takesInput = (content: Locator) => content.evaluate((element) => !element.closest('[inert]'));

const hasPainted = (page: Page) =>
    page.evaluate(() => performance.getEntriesByName('first-contentful-paint').length > 0);

// How many round trips the page waits for one after another, whatever the speed of the server, the network and the
// processor: each round lets go every request that the page has made so far, and no other until it stops asking. On a
// repeat load the files come from the cache, so only the requests for data are held.
export async function rounds(page: Page, path: string, ready: Locator, load: PageLoad['load']) {
    const traffic = await Traffic.of(page);
    await traffic.hold(load === 'repeat' ? 'data' : undefined);
    const inTurn = async () => {
        const turns: string[][] = [];
        let shown = 0;
        let usable = 0;
        await traffic.quiet();
        while (traffic.holds) {
            expect(turns.length, `${path} stops asking within ${MOST_ROUNDS} rounds`).toBeLessThan(MOST_ROUNDS);
            turns.push(await traffic.release());
            await traffic.quiet();
            if (!shown && (await ready.isVisible()) && (await hasPainted(page))) shown = turns.length;
            if (!usable && shown && (await takesInput(ready))) usable = turns.length;
        }
        return { counts: { shown, usable, complete: turns.length }, turns };
    };
    const [counted] = await Promise.all([inTurn(), page.goto(path, { waitUntil: 'commit' })]);
    await expect(ready, `${path} is usable`).toBeVisible();
    return counted;
}

// Resource Timing's `transferSize` is 0 for a response from the cache, and else the body as it was sent and 300 bytes
// for its headers, or those 300 alone for one that the server answered 304.
export async function open(page: Page, path: string, ready: Locator) {
    const traffic = await Traffic.of(page);
    await observe(page);
    await slowDown(traffic.client, SLOWDOWN);
    await page.goto(path, { waitUntil: 'commit' });
    await ready.waitFor();
    const shown = await page.evaluate(() => performance.now());
    const usable = await ready.evaluate(async (element) => {
        while (element.closest('[inert]')) await new Promise(requestAnimationFrame);
        return performance.now();
    });
    await traffic.quiet();
    const read = await page.evaluate(() => {
        const entries = [
            ...performance.getEntriesByType('navigation'),
            ...performance.getEntriesByType('resource'),
        ] as PerformanceResourceTiming[];
        const sent = entries.filter((entry) => entry.transferSize > 0);
        return {
            requests: sent.length,
            bytes: sent.reduce((sum, entry) => sum + entry.transferSize, 0),
            firstPaint: performance.getEntriesByName('first-contentful-paint')[0].startTime,
            lastResponse: Math.max(...entries.map((entry) => entry.responseEnd)),
            ...window.observed,
        };
    });
    return {
        counts: { requests: read.requests, kB: Math.round(read.bytes / 1000) },
        milliseconds: {
            firstPaint: Math.round(read.firstPaint),
            // The document may hold the content before the stylesheets let it paint.
            shown: Math.round(Math.max(shown, read.firstPaint)),
            usable: Math.round(usable),
            lastResponse: Math.round(read.lastResponse),
            longTasks: read.longTasks,
        },
        layoutShift: Math.round(read.layoutShift * 1000) / 1000,
    };
}

// Measures `run`, which does the action `times` times, on the machine's processor and on one four times slower, with
// what follows it until the page is quiet.
export async function interact(
    page: Page,
    { action, times, isEvent = true }: { action: string; times: number; isEvent?: boolean },
    run: () => Promise<unknown>,
): Promise<Interaction[]> {
    const traffic = await Traffic.of(page);
    await traffic.client.send('Performance.enable');
    const measured: Interaction[] = [];
    for (const slowdown of [1, SLOWDOWN]) {
        await slowDown(traffic.client, slowdown);
        await page.evaluate(() => void (window.observed.events = []));
        const before = await mainThread(traffic.client);
        await run();
        await traffic.quiet();
        const spent = (await mainThread(traffic.client)) - before;
        const longest = new Map<number, number>();
        for (const { interaction, duration } of await page.evaluate(() => window.observed.events)) {
            if (interaction) longest.set(interaction, Math.max(duration, longest.get(interaction) ?? 0));
        }
        measured.push({
            action,
            slowdown,
            times,
            durations: isEvent ? [...longest.values()] : undefined,
            mainThread: Math.round((spent * 1000) / times),
        });
    }
    return measured;
}

const slowDown = (client: CDPSession, rate: number) => client.send('Emulation.setCPUThrottlingRate', { rate });

// In seconds.
async function mainThread(client: CDPSession) {
    const { metrics } = await client.send('Performance.getMetrics');
    return metrics.find(({ name }) => name === 'TaskDuration')!.value;
}

// From before the page's first script. An event under 104 ms isn't buffered for an observer that starts later, and the
// browser keeps 250 resources unless the page asks for more. The types leave out what is Chromium's alone.
export const observe = (page: Page) =>
    page.addInitScript(() => {
        performance.setResourceTimingBufferSize(1_000);
        const observed: Window['observed'] = { longTasks: [], layoutShift: 0, events: [] };
        window.observed = observed;
        new PerformanceObserver((list) => {
            for (const { duration } of list.getEntries()) observed.longTasks.push(duration);
        }).observe({ type: 'longtask' });
        new PerformanceObserver((list) => {
            for (const shift of list.getEntries() as (PerformanceEntry & {
                value: number;
                hadRecentInput: boolean;
            })[]) {
                if (!shift.hadRecentInput) observed.layoutShift += shift.value;
            }
        }).observe({ type: 'layout-shift' });
        new PerformanceObserver((list) => {
            for (const event of list.getEntries() as (PerformanceEventTiming & {
                interactionId: number;
            })[]) {
                observed.events.push({ interaction: event.interactionId, duration: event.duration });
            }
        }).observe({ type: 'event', durationThreshold: 16 } as PerformanceObserverInit);
    });
