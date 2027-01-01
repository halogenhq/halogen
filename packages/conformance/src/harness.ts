import { registerCatalog, translator } from '@halogenhq/core';
import {
    HttpResponseError,
    http,
    mergeDataIntoQueryString,
    router,
    type HttpClient,
    type HttpRequestConfig,
    type Method,
    type RequestPayload,
    type UrlMethodPair,
    type VisitOptions,
} from '@inertiajs/core';
import { fireEvent, screen, waitFor } from '@testing-library/dom';
import axe from 'axe-core';
import { afterEach, beforeEach, expect, onTestFinished, vi, type MockInstance } from 'vitest';
import messages from '@halogenhq/core/lang/en.json';
import vietnamese from '@halogenhq/core/lang/vi.json';
import type { Message, Query } from './case.gen';
import type { Unmount } from './scene';

const catalogUrl = 'conformance/en.js';
registerCatalog(catalogUrl, messages);
const t = translator({ panel: { locale: 'en', catalogUrl } });

// Every scene renders in `en`, unless its page is `inVietnamese`.
export function message({ message, replace }: Message): string {
    return t(message, replace);
}

const vietnameseUrl = 'conformance/vi.js';
registerCatalog(vietnameseUrl, vietnamese);

// The props of a page whose panel speaks and formats in Vietnamese, and its words.
export const inVietnamese = {
    panel: { locale: 'vi', formattingLocale: 'vi', catalogUrl: vietnameseUrl },
};
export const sayVietnamese = translator(inVietnamese);

// A request that the panel asked Inertia's router for, which every renderer's adapter shares: the query string that a
// GET sends, whatever the shape of the data it was given, and the body that any other method sends.
export type Visit = {
    method: Method;
    path: string;
    query: URLSearchParams;
    data: RequestPayload | undefined;
    options: VisitOptions;
};

type Href = string | URL | UrlMethodPair;

// Registers the hooks that record each test's visits, which a page without a server leaves unsent.
export function recordVisits(): Visit[] {
    const visits: Visit[] = [];
    const spies: MockInstance[] = [];
    const record = (method: Method, href: Href, data: RequestPayload | undefined, options: VisitOptions = {}) => {
        const url = typeof href === 'object' && 'url' in href ? href.url : String(href);
        const [merged] = mergeDataIntoQueryString(method, url, method === 'get' ? (data ?? {}) : {});
        const { pathname, searchParams } = new URL(merged, location.href);
        visits.push({ method, path: pathname, query: searchParams, data, options });
    };
    beforeEach(() => {
        visits.length = 0;
        const helper = (method: 'get' | 'post' | 'put' | 'patch') =>
            vi
                .spyOn(router, method)
                .mockImplementation((href: Href, data?: RequestPayload, options?: VisitOptions) =>
                    record(method, href, data, options),
                );
        spies.push(
            helper('get'),
            helper('post'),
            helper('put'),
            helper('patch'),
            vi
                .spyOn(router, 'delete')
                .mockImplementation((href: Href, options?: VisitOptions) =>
                    record('delete', href, options?.data, options),
                ),
            vi
                .spyOn(router, 'visit')
                .mockImplementation((href: Href, options?: VisitOptions) =>
                    record(options?.method ?? 'get', href, options?.data, options),
                ),
            vi
                .spyOn(router, 'reload')
                .mockImplementation((options?: VisitOptions) =>
                    record(options?.method ?? 'get', location.href, options?.data, options),
                ),
            // A client-side visit and a prefetch send no request.
            vi.spyOn(router, 'replace').mockImplementation(() => {}),
            vi.spyOn(router, 'prefetch').mockImplementation(() => {}),
        );
    });
    afterEach(() => {
        for (const spy of spies.splice(0)) spy.mockRestore();
    });
    return visits;
}

// Picks `option` of the select `name`: a native one, or a combobox whose list opens on a click.
export async function choose(name: Message | string, option: string): Promise<void> {
    const [select] = await find({ role: 'combobox', name });
    if (select instanceof HTMLSelectElement) {
        fireEvent.change(select, { target: { value: option } });
        return;
    }
    fireEvent.click(select);
    const [item] = await find({ role: 'option', name: option });
    fireEvent.click(item);
}

// Waits for the lazy chunks that the elements need, with Testing Library's `find` queries, which a renderer's binding
// may configure, as its `asyncWrapper` does.
export function find(query: Query): Promise<HTMLElement[]> {
    const wait = { timeout: 5000 };
    if ('role' in query) {
        const { name } = query;
        return screen.findAllByRole(query.role, { name: typeof name === 'object' ? message(name) : name }, wait);
    }
    if ('label' in query) return screen.findAllByLabelText(query.label, undefined, wait);
    if ('hook' in query) {
        const { hook, text } = query;
        return waitFor(() => {
            const found = [...document.querySelectorAll<HTMLElement>(`[${hook}]`)].filter(
                (element) => element.textContent === text,
            );
            if (found.length === 0) throw new Error(`Found no element with ${hook} whose text is "${text}"`);
            return found;
        }, wait);
    }
    const { text } = query;
    return screen.findAllByText(typeof text === 'object' ? message(text) : text, undefined, wait);
}

// Waits until what the last event changed shows, whichever turn the renderer's framework draws it in.
export function settle(): Promise<void> {
    return waitFor(() => new Promise<void>((resolve) => setTimeout(resolve)));
}

export async function click(element: Element, init?: MouseEventInit): Promise<void> {
    fireEvent.click(element, init);
    await settle();
}

export async function type(input: Element, value: string): Promise<void> {
    const event = input instanceof HTMLSelectElement ? 'change' : 'input';
    fireEvent[event](input, { target: { value } });
    await settle();
}

export async function press(element: Element, key: string, init: KeyboardEventInit = {}): Promise<boolean> {
    const isUntaken = fireEvent.keyDown(element, { key, code: key === ' ' ? 'Space' : key, ...init });
    await settle();
    return isUntaken;
}

export async function focus(element: HTMLElement): Promise<void> {
    element.focus();
    await settle();
}

// Focuses `element` as the keyboard does, which opens its tooltip.
export async function tabTo(element: HTMLElement): Promise<void> {
    await press(document.activeElement ?? document.body, 'Tab');
    await focus(element);
}

// jsdom has no Web Animations, with which a sheet over another part of the page dims what lies behind it.
export function withoutAnimations() {
    const animation = Object.assign(new EventTarget(), {
        finished: Promise.resolve(),
        currentTime: 0,
        cancel() {},
        pause() {},
        play() {},
        finish() {},
    });
    Element.prototype.animate = () => animation as unknown as Animation;
    onTestFinished(() => void Reflect.deleteProperty(Element.prototype, 'animate'));
}

// The browser's file dialog, which has no role, gives the input its files.
export const chooser = () =>
    waitFor(() => {
        const input = document.querySelector<HTMLInputElement>('input[type=file]');
        if (!input) throw new Error('The page takes no file');
        return input;
    });
export async function chooseFiles(...chosen: File[]) {
    fireEvent.change(await chooser(), { target: { files: chosen } });
    await settle();
}

export async function blur(element: HTMLElement): Promise<void> {
    element.focus();
    element.blur();
    await settle();
}

// The first element that `role` and `name` find, once it shows.
export async function get<E extends HTMLElement = HTMLElement>(role: string, name?: string | RegExp): Promise<E> {
    return screen.findByRole<E>(role, { name }, { timeout: 5000 });
}

export async function labelled<E extends HTMLElement = HTMLInputElement>(label: string | RegExp): Promise<E> {
    return screen.findByLabelText<E>(label, undefined, { timeout: 5000 });
}

// Lays out every input group wider than what it holds, and returns the width that a popup anchored to one reads.
export function layOutInputGroups(): string {
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
        const width = this.dataset.slot === 'input-group' ? 320 : 24;
        return { x: 0, y: 0, top: 0, left: 0, right: width, bottom: 24, width, height: 24 } as DOMRect;
    });
    return '320px';
}

// What an element says, without the spaces that a component's markup leaves between its parts.
export function said(element: Element | null | undefined): string | undefined {
    return element?.textContent?.replaceAll(/\s+/g, ' ').trim();
}

// What an element's `aria-describedby` points at says.
export function described(element: Element): string {
    const ids = element.getAttribute('aria-describedby')?.split(' ') ?? [];
    return ids.map((id) => said(document.getElementById(id)) ?? '').join(' ');
}

// What the page's live regions announce.
export const announced = () => screen.queryAllByRole('status').map(said);

// An answer with a status of its own, where any other is a `200`. One without data has no body.
class Reply {
    constructor(
        readonly status: number,
        readonly data?: unknown,
    ) {}
}

export const reply = (status: number, data?: unknown) => new Reply(status, data);

type Answer = (config: HttpRequestConfig) => unknown;

type Held = {
    url: string;
    body: Record<string, unknown> & { state: Record<string, unknown> };
    answer: (data: unknown) => Promise<void>;
    fail: (status: number, message: string, errors?: Record<string, string[]>) => Promise<void>;
};

// Registers the hooks that stand a server behind Inertia's HTTP client, which every renderer's adapter shares: it keeps
// each request, and answers `[]` until a test gives it another answer.
export function server() {
    const requests: HttpRequestConfig[] = [];
    let answer: Answer = () => [];
    let client: HttpClient;
    beforeEach(() => {
        requests.length = 0;
        answer = () => [];
        client = http.getClient();
        http.setClient({
            request: async (config) => {
                requests.push(config);
                const given = await answer(config);
                const { status, data } = given instanceof Reply ? given : reply(200, given);
                return { status, data: data === undefined ? '' : JSON.stringify(data), headers: {} };
            },
        });
    });
    afterEach(() => http.setClient(client));
    return {
        requests,
        answers(next: Answer) {
            answer = next;
        },
        // Holds each request until the test answers it, in the order that it chooses.
        holds(): Held[] {
            const held: Held[] = [];
            answer = (config) =>
                new Promise((resolve, reject) => {
                    held.push({
                        url: config.url,
                        body: config.data as Held['body'],
                        async answer(data) {
                            resolve(data);
                            await settle();
                        },
                        async fail(status, message, errors) {
                            const data = JSON.stringify({ message, errors });
                            reject(new HttpResponseError(message, { status, data, headers: {} }));
                            await settle();
                        },
                    });
                });
            return held;
        },
    };
}

// Registers the hooks that give each test a container in the document and collect the errors that it logs and reports.
export function stage<S>(mount: (scene: S, container: HTMLElement) => Unmount | Promise<Unmount>) {
    const errors: unknown[][] = [];
    let container: HTMLElement | undefined;
    let unmount: Unmount | undefined;
    let logged: MockInstance<typeof console.error> | undefined;
    const report = (event: ErrorEvent) => {
        event.preventDefault();
        errors.push([event.error]);
    };

    beforeEach(() => {
        errors.length = 0;
        logged = vi.spyOn(console, 'error').mockImplementation((...args) => void errors.push(args));
        window.addEventListener('error', report);
        container = document.body.appendChild(document.createElement('div'));
    });

    afterEach(async () => {
        await unmount?.();
        unmount = undefined;
        container?.remove();
        logged?.mockRestore();
        window.removeEventListener('error', report);
    });

    return {
        async show(scene: S) {
            unmount = await mount(scene, container!);
            // A part whose code arrives after a test pressed it takes its place, and forgets the press.
            await waitFor(() => vi.dynamicImportSettled());
        },
        // Takes the scene away, so that a test may show another.
        async clear() {
            await unmount?.();
            unmount = undefined;
            container!.remove();
            container = document.body.appendChild(document.createElement('div'));
        },
        // Fails when a component renders as unknown, when anything logged an error, or when axe finds a violation of
        // WCAG 2.2 A or AA in the document, which holds the popups and modals beside the container.
        async audit() {
            expect(document.body.textContent).not.toContain(messages['forms.unknown_component']);
            const { violations } = await axe.run(document.body, {
                runOnly: {
                    type: 'tag',
                    values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'],
                },
                // jsdom lays nothing out, so axe can't measure contrast; the E2E audits measure it.
                rules: { 'color-contrast': { enabled: false } },
                // axe takes no frame of jsdom for one of its window.
                iframes: false,
            });
            const found = violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`);
            expect(found, found.join('\n')).toEqual([]);
            expect(errors).toEqual([]);
        },
    };
}
