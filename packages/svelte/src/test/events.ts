import { fireEvent as events } from '@testing-library/dom';
import { createRawSnippet, flushSync } from 'svelte';

// What `run` changes is drawn once it returns.
export function act(run: () => void) {
    run();
    flushSync();
}

export const fireEvent = {
    click: (element: Element) => act(() => void events.click(element)),
    input: (element: Element, value: string) => act(() => void events.input(element, { target: { value } })),
    keyDown: (element: Element, init: object) => act(() => void events.keyDown(element, init)),
};

export const html = (markup: string) => createRawSnippet(() => ({ render: () => markup }));
