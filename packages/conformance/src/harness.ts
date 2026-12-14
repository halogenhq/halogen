import { translator, type SharedProps } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/dom';
import axe from 'axe-core';
import { afterEach, beforeEach, expect, vi, type MockInstance } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import type { Message, Query } from './case.gen';
import type { Unmount } from './scene';

const t = translator({ panel: { locale: 'en' } as SharedProps['panel'], translations });

/** The panel's message `key` in `en`, the locale that every scene renders in. */
function message({ message, replace }: Message): string {
    return t(message, replace);
}

/**
 * The elements that `query` finds, once the lazy chunks they need, such as a modal's or an editor's, have loaded, by
 * Testing Library's `find` queries, which a renderer's binding may configure, as its `asyncWrapper` does.
 */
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

/**
 * Registers the hooks that give each test a container in the document and collect what it logs as errors, and returns
 * what a test shows its scene with, through `mount`, and audits the page with.
 */
export function stage<S>(mount: (scene: S, container: HTMLElement) => Unmount | Promise<Unmount>) {
    const errors: unknown[][] = [];
    let container: HTMLElement | undefined;
    let unmount: Unmount | undefined;
    let logged: MockInstance<typeof console.error> | undefined;

    beforeEach(() => {
        errors.length = 0;
        logged = vi.spyOn(console, 'error').mockImplementation((...args) => void errors.push(args));
        container = document.body.appendChild(document.createElement('div'));
    });

    afterEach(async () => {
        await unmount?.();
        unmount = undefined;
        container?.remove();
        logged?.mockRestore();
    });

    return {
        /** Renders `scene` through the mount. */
        async show(scene: S) {
            unmount = await mount(scene, container!);
        },
        /**
         * Fails when a component renders as unknown, when anything logged an error, or when axe finds a violation of
         * WCAG 2.2 at level A or AA in the document, which holds the popups and modals beside the container.
         */
        async audit() {
            expect(document.body.textContent).not.toContain(translations['forms.unknown_component']);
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
