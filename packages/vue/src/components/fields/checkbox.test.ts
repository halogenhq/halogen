// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup } from '@/test/draw';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import CheckboxField from '@/components/fields/checkbox.vue';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('CheckboxField', () => {
    it('shows the value and writes a boolean', async () => {
        const { onChange } = controlled(true, (props) => h(CheckboxField, { component: base, ...props }));
        const checkbox = screen.getByRole('checkbox');
        expect(checkbox.getAttribute('aria-checked')).toBe('true');
        await fireEvent.click(checkbox);
        expect(onChange).toHaveBeenLastCalledWith(false);
        expect(checkbox.getAttribute('aria-checked')).toBe('false');
    });

    it('gives a label alone the whole row, and not one with a helper text', () => {
        const row = () => screen.getByRole('checkbox').closest('[data-slot="field"]')!.classList.contains('choice-row');
        controlled(true, (props) => h(CheckboxField, { component: base, ...props }));
        expect(row()).toBe(true);
        cleanup();
        controlled(true, (props) => h(CheckboxField, { component: { ...base, helperText: 'On the site.' }, ...props }));
        expect(row()).toBe(false);
    });
});
