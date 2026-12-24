import { fireEvent as events } from '@testing-library/dom';
import { createRawSnippet, flushSync } from 'svelte';

// What `run` changes is drawn once it returns.
export function act(run: () => void) {
    run();
    flushSync();
}

type Fire = (element: Element | Document | Window, init?: object) => void;

const fired = Object.fromEntries(
    Object.entries(events).map(([name, fire]): [string, Fire] => [
        name,
        (element, init) => act(() => void fire(element, init)),
    ]),
) as Record<keyof typeof events, Fire>;

const fire = (element: Element | Document | Window, event: Event) => act(() => void events(element, event));

export const fireEvent = Object.assign(fire, {
    ...fired,
    // As typing does, or a choice in a native select.
    input: (element: Element, value: string) =>
        act(
            () =>
                void events[element instanceof HTMLSelectElement ? 'change' : 'input'](element, { target: { value } }),
        ),
});

export const html = (markup: string) => createRawSnippet(() => ({ render: () => markup }));

// What an element says, without the spaces that its component's markup leaves between its parts.
export const textOf = (element: Element | null | undefined) => element?.textContent?.replaceAll(/\s+/g, ' ').trim();

// Where a link leads within the page's origin, which Inertia writes into the address of each of its links.
export const pathOf = (link: Element) => link.getAttribute('href')?.replace(window.location.origin, '');
