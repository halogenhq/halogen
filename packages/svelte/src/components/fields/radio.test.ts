// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import RadioField from '@/components/fields/radio.svelte';
import { base, controlled, options, picker } from '@/test/fields';

afterEach(cleanup);

describe('RadioField', () => {
    it('checks the value and writes the chosen option', async () => {
        const component = { ...picker, options };
        const { onChange } = controlled('draft', (props) => part(RadioField, { component, ...props }));
        expect(screen.getByRole('radio', { name: 'Draft' }).getAttribute('aria-checked')).toBe('true');
        await fireEvent.click(screen.getByRole('radio', { name: 'Published' }));
        expect(onChange).toHaveBeenLastCalledWith('published');
        expect(screen.getByRole('radio', { name: 'Published' }).getAttribute('aria-checked')).toBe('true');
    });

    it("writes a boolean from a boolean radio, labelled from the locale's catalog", async () => {
        const component = { ...base, boolean: true };
        const { onChange } = controlled(true, (props) => part(RadioField, { component, ...props }));
        expect(screen.getByRole('radio', { name: 'Yes' }).getAttribute('aria-checked')).toBe('true');
        await fireEvent.click(screen.getByRole('radio', { name: 'No' }));
        expect(onChange).toHaveBeenLastCalledWith(false);
        await fireEvent.click(screen.getByRole('radio', { name: 'Yes' }));
        expect(onChange).toHaveBeenLastCalledWith(true);
    });

    it('describes an option under its label', () => {
        const component = { ...base, options, descriptions: { published: 'Readers can see it.' } };
        controlled('draft', (props) => part(RadioField, { component, ...props }));
        const published = screen.getByRole('radio', { name: 'Published' });
        const description = document.getElementById(published.getAttribute('aria-describedby') ?? '');
        expect(description?.textContent).toBe('Readers can see it.');
        const draft = screen.getByRole('radio', { name: 'Draft' });
        expect(draft.getAttribute('aria-describedby')).toBeNull();
        const isRow = (radio: HTMLElement) => radio.closest('[data-slot="field"]')!.classList.contains('choice-row');
        expect([isRow(published), isRow(draft)], 'a label alone takes the whole row').toEqual([false, true]);
    });

    it('lays its options out in its columns, down each one, and keeps a disabled option from being checked', async () => {
        const component = { ...base, options, columns: { default: 2 }, gridDirection: 'column' as const };
        const { onChange } = controlled('draft', (props) =>
            part(RadioField, { component: { ...component, disabledOptions: ['published'] }, ...props }),
        );
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(published);
        expect(onChange).not.toHaveBeenCalled();
        expect(document.querySelector('[data-slot="grid"]')?.className).toContain('columns-(--choice-columns)');
    });

    it("dims a disabled option's label with its radio, and marks a required legend as a label is marked", () => {
        const component = { ...base, options, required: true, disabledOptions: ['published'] };
        controlled('draft', (props) => part(RadioField, { component, ...props }));
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.closest('[data-slot="field"]')?.getAttribute('data-disabled')).toBe('true');
        expect(
            screen.getByRole('radio', { name: 'Draft' }).closest('[data-slot="field"]')?.hasAttribute('data-disabled'),
        ).toBe(false);
        const legend = document.querySelector('[data-slot="field-legend"]')!;
        expect(legend.querySelector('[aria-hidden="true"]')?.className).toContain('text-destructive');
        // As far over its options as a label is over its control.
        expect(legend.className.split(' ')).toContain('mb-2');
        expect(legend.className.split(' ')).not.toContain('mb-1.5');
    });
});
