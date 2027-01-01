// @vitest-environment jsdom
import type { RichEditor } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { act, cleanup } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { RichEditorField as LoadedField } from '@/components/fields/rich-editor';
import PartSuspense from '@/components/suspense.vue';
import { base, controlled, framed } from '@/test/fields';

// Under the boundary that a form gives it, which waits for the host's extensions.
const Suspended = (_: object, { attrs }: { attrs: object }) =>
    h(PartSuspense, null, () => h(LoadedField, attrs as never));
Suspended.inheritAttrs = false;
const RichEditorField = framed(Suspended);

afterEach(cleanup);

describe('RichEditorField', () => {
    const article = {
        ...base,
        name: 'body',
        label: 'Body',
        toolbarButtons: [
            ['bold', { label: 'Heading', tools: ['h2', 'h3'], textualButtons: true }],
            ['textColor', 'table', 'details'],
            ['undo'],
        ],
        textColors: [{ name: 'red', label: 'Red', color: '#dc2626', darkColor: '#f87171' }],
        fileAttachmentsAcceptedFileTypes: [],
    } satisfies RichEditor;

    it("moves the groups that don't fit the toolbar's width into its overflow menu", async () => {
        const width = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            return { width: this.dataset.group ? 100 : 32 } as DOMRect;
        });
        const room = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(250);
        controlled('<p>Hello</p>', (props) => h(RichEditorField, { component: article, ...props }));
        await screen.findByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(screen.queryByRole('button', { name: 'Undo' })).toBeNull());
        expect(screen.getByRole('button', { name: 'Table' })).toBeTruthy();
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'More formatting' })));
        const undo = await screen.findByRole('menuitem', { name: 'Undo' });
        expect(undo.getAttribute('aria-disabled')).toBe('true');
        width.mockRestore();
        room.mockRestore();
    });

    it('keeps the first tools of a toolbar too narrow for a group, however often it is measured', async () => {
        const measures: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(measure: () => void) {
                    measures.push(measure);
                }
                observe() {}
                unobserve() {}
                disconnect() {}
            },
        );
        const width = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            if (this.closest('[hidden]')) return { width: 0 } as DOMRect;
            return { width: this.dataset.group ? 100 : 32 } as DOMRect;
        });
        const room = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(80);
        controlled('<p>Hello</p>', (props) => h(RichEditorField, { component: article, ...props }));
        await screen.findByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(screen.queryByRole('button', { name: 'Heading' })).toBeNull());
        await act(() => measures.forEach((measure) => measure()));
        expect(screen.queryByRole('button', { name: 'Heading' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Bold' })).toBeTruthy();
        width.mockRestore();
        room.mockRestore();
        vi.unstubAllGlobals();
    });
});
