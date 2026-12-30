// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { RadioField } from '@/components/fields/radio';
import { base, controlled, options } from '@/test/fields';

afterEach(cleanup);

describe('RadioField', () => {
    it('lays its options out in its columns, down each one, and keeps a disabled option from being checked', () => {
        const component = { ...base, options, columns: { default: 2 }, gridDirection: 'column' as const };
        const { onChange } = controlled('draft', (props) => (
            <RadioField component={{ ...component, disabledOptions: ['published'] }} {...props} />
        ));
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(published);
        expect(onChange).not.toHaveBeenCalled();
        expect(document.querySelector('[data-slot="grid"]')?.className).toContain('columns-(--choice-columns)');
    });

    it("marks a disabled option's field as disabled", () => {
        const component = { ...base, options, required: true, disabledOptions: ['published'] };
        controlled('draft', (props) => <RadioField component={component} {...props} />);
        const published = screen.getByRole('radio', { name: 'Published' });
        expect(published.closest('[data-slot="field"]')?.getAttribute('data-disabled')).toBe('true');
        expect(
            screen.getByRole('radio', { name: 'Draft' }).closest('[data-slot="field"]')?.hasAttribute('data-disabled'),
        ).toBe(false);
    });
});
