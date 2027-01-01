// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import BareToggleButtonsField from '@/components/fields/toggle-buttons.svelte';
import { base, controlled, options, framed } from '@/test/fields';

const ToggleButtonsField = framed(BareToggleButtonsField, { group: true });

afterEach(cleanup);

describe('ToggleButtonsField', () => {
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
        await act(() => draft.focus());
        await fireEvent.keyDown(draft, { key: 'ArrowRight' });
        expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Published' }));
        vi.unstubAllGlobals();
        vi.restoreAllMocks();
    });
});
