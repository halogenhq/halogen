import { registerCatalog, translator } from '@halogenhq/core';
import {
    mergeDataIntoQueryString,
    router,
    type Method,
    type RequestPayload,
    type UrlMethodPair,
    type VisitOptions,
} from '@inertiajs/core';
import { fireEvent, screen, waitFor } from '@testing-library/dom';
import axe from 'axe-core';
import { afterEach, beforeEach, expect, vi, type MockInstance } from 'vitest';
import messages from '@halogenhq/core/lang/en.json';
import type { Message, Query } from './case.gen';
import type { Unmount } from './scene';

const catalogUrl = 'conformance/en.js';
registerCatalog(catalogUrl, messages);
const t = translator({ panel: { locale: 'en', catalogUrl } });

// Every scene renders in `en`.
export function message({ message, replace }: Message): string {
    return t(message, replace);
}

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
            });
            expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual(
                [],
            );
            expect(errors).toEqual([]);
        },
    };
}
