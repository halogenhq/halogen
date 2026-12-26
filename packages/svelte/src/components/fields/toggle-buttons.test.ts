// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import BareToggleButtonsField from '@/components/fields/toggle-buttons.svelte';
import { base, classes, controlled, field, options, framed } from '@/test/fields';

const ToggleButtonsField = framed(BareToggleButtonsField, { group: true });

afterEach(cleanup);

describe('ToggleButtonsField', () => {
    it('fills its columns top to bottom with buttons as wide as a column, in the column direction', () => {
        const component = { ...base, options, columns: { default: 2 }, gridDirection: 'column' as const };
        controlled('draft', (props) => part(ToggleButtonsField, { component, ...props }));
        const draft = screen.getByRole('button', { name: 'Draft' });
        expect(draft.parentElement!.className).toContain('columns-');
        expect(draft.className).toMatch(/(^|\s)flex(\s|$)/);
        expect(draft.className).not.toContain('inline-flex');
        expect(draft.className).toContain('w-full');
    });

    it('keeps separate edges when grouped choices have explicit columns', () => {
        const component = { ...base, options, grouped: true, columns: { default: 2 } };
        controlled('draft', (props) => part(ToggleButtonsField, { component, ...props }));
        const group = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(group.classList).toContain('grid');
        expect(group.getAttribute('data-spacing')).toBe('2');
    });

    it("keeps the registry's gap between separate buttons, which only wrap when they aren't joined", () => {
        controlled('draft', (props) => part(ToggleButtonsField, { component: { ...base, options }, ...props }));
        const separate = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(separate.style.getPropertyValue('--gap')).toBe('2');
        expect(separate.className).toContain('flex-wrap');
        cleanup();
        controlled('draft', (props) =>
            part(ToggleButtonsField, { component: { ...base, options, grouped: true }, ...props }),
        );
        const joined = screen.getByRole('button', { name: 'Draft' }).parentElement!;
        expect(joined.getAttribute('data-spacing')).toBe('0');
        expect(joined.className).not.toContain('flex-wrap');
    });

    it('joins grouped buttons in one row while it fits, parts them to wrap once it does not, and joins them again', async () => {
        const observers = new Set<() => void>();
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(private report: () => void) {}
                observe() {
                    observers.add(this.report);
                }
                disconnect() {
                    observers.delete(this.report);
                }
            },
        );
        const widths = { row: 400, field: 300 };
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(function (this: HTMLElement) {
            return this.tagName === 'DIV' && !!this.querySelector(':scope > [aria-pressed]') ? widths.row : 0;
        });
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(function (this: HTMLElement) {
            return this.dataset.slot === 'field-set' ? widths.field : 0;
        });
        controlled('draft', (props) =>
            part(ToggleButtonsField, { component: { ...base, options, grouped: true }, ...props }),
        );
        const draft = screen.getByRole('button', { name: 'Draft' });
        const group = draft.parentElement!;
        await act(() => {});
        // Never a column: the buttons stay in rows, and the arrows move along them.
        expect(group.getAttribute('data-orientation')).toBe('horizontal');
        expect(group.getAttribute('data-spacing')).toBe('2');
        expect(group.className).toContain('flex-wrap');
        // A narrower font can make the joined row fit below its original width.
        widths.row = 340;
        widths.field = 350;
        await act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-spacing')).toBe('0');
        widths.field = 300;
        await act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-spacing')).toBe('2');
        widths.field = 500;
        await act(() => observers.forEach((report) => report()));
        expect(group.getAttribute('data-orientation')).toBe('horizontal');
        expect(group.getAttribute('data-spacing')).toBe('0');
        expect(group.className).not.toContain('flex-wrap');
        await act(() => draft.focus());
        await fireEvent.keyDown(draft, { key: 'ArrowRight' });
        expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Published' }));
        vi.unstubAllGlobals();
        vi.restoreAllMocks();
    });
});

describe("a field's control takes the density's height", () => {
    it("as toggle buttons, at the height of the field's size", () => {
        field('draft', (props) => part(ToggleButtonsField, { component: { ...base, options }, ...props }));
        expect(classes(screen.getByRole('button', { name: 'Draft' }))).toEqual(
            expect.arrayContaining(['h-8', 'min-w-8']),
        );
        cleanup();
        field('draft', (props) => part(ToggleButtonsField, { component: { ...base, options, size: 'sm' }, ...props }));
        expect(classes(screen.getByRole('button', { name: 'Draft' }))).toEqual(
            expect.arrayContaining(['h-7', 'min-w-7']),
        );
    });
});
