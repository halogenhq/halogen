// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import RadioField from '@/components/fields/radio.svelte';
import { base, controlled, options } from '@/test/fields';

afterEach(cleanup);

describe('RadioField', () => {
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

    it('draws its options as cards that their titles alone name, and chooses one from anywhere on its card', async () => {
        const cards = {
            ...base,
            options,
            cards: true,
            icons: { draft: 'pencil' as const },
            descriptions: { published: 'Everyone.' },
        };
        const { onChange } = controlled('draft', (props) => part(RadioField, { component: cards, ...props }));
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.getAttribute('aria-describedby')).toBe(screen.getByText('Everyone.').id);
        expect(screen.getByRole('radio', { name: 'Draft' }).closest('label')?.querySelector('svg')).not.toBeNull();
        expect(published.closest('label')?.querySelector('svg')).toBeNull();
        await fireEvent.click(screen.getByText('Everyone.'));
        expect(onChange).toHaveBeenCalledWith('published');
    });
});
