// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { CheckboxField } from '@/components/fields/checkbox';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('CheckboxField', () => {
    it('shows the value and writes a boolean', () => {
        const { onChange } = controlled(true, (props) => <CheckboxField component={base} {...props} />);
        const checkbox = screen.getByRole('checkbox');
        expect(checkbox.getAttribute('aria-checked')).toBe('true');
        fireEvent.click(checkbox);
        expect(onChange).toHaveBeenLastCalledWith(false);
        expect(checkbox.getAttribute('aria-checked')).toBe('false');
    });
});
