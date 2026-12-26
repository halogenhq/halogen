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
    it("presses the chosen option's button and writes another, keeping a choice on a required column", async () => {
        const component = { ...base, options, colors: { published: 'success' as const } };
        const { onChange } = controlled('draft', (props) => part(ToggleButtonsField, { component, ...props }));
        const draft = screen.getByRole('button', { name: 'Draft' });
        expect(draft.getAttribute('aria-pressed')).toBe('true');
        await fireEvent.click(screen.getByRole('button', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        const published = screen.getByRole('button', { name: 'Published' });
        expect(published.className).toContain('data-pressed:bg-(--tone)');
        expect(published.classList).toContain('color-success');
        await fireEvent.click(published);
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('writes null when a nullable choice is pressed again, and booleans from a boolean field', async () => {
        const nullable = { ...base, options, nullable: true };
        const first = controlled('draft', (props) => part(ToggleButtonsField, { component: nullable, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Draft' }));
        expect(first.onChange).toHaveBeenLastCalledWith(null);
        cleanup();
        const boolean = { ...base, boolean: true };
        const second = controlled(true, (props) => part(ToggleButtonsField, { component: boolean, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'No' }));
        expect(second.onChange).toHaveBeenLastCalledWith(false);
    });

    it('writes the list of the chosen options when it chooses several', async () => {
        const component = { ...base, options, multiple: true };
        const { onChange } = controlled(['draft'], (props) => part(ToggleButtonsField, { component, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith(['draft', 'published']);
        await fireEvent.click(screen.getByRole('button', { name: 'Draft' }));
        expect(onChange).toHaveBeenLastCalledWith(['published']);
    });

    it('shows its icons alone with tooltips, names each button for a screen reader, and skips a disabled one', async () => {
        const component = {
            ...base,
            options,
            icons: { draft: 'pencil' as const, published: 'globe' as const },
            tooltips: { draft: 'Only the staff see it', published: 'Readers see it' },
            hiddenButtonLabels: true,
            disabledOptions: ['published'],
            size: 'lg' as const,
            fullWidth: true,
        };
        const { onChange } = controlled('draft', (props) => part(ToggleButtonsField, { component, ...props }));
        const published = screen.getByRole('button', { name: 'Published' });
        expect(screen.getByText('Published').className).toContain('sr-only');
        expect(published.hasAttribute('disabled') || published.getAttribute('aria-disabled') === 'true').toBe(true);
        await fireEvent.click(published);
        expect(onChange).not.toHaveBeenCalled();
        expect(published.className).toContain('flex-1');
        await fireEvent.focus(screen.getByRole('button', { name: 'Draft' }));
        expect(await screen.findByText('Only the staff see it')).toBeTruthy();
    });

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
