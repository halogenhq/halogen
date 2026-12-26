// @vitest-environment jsdom
import { cleanup, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { CheckboxField } from '@/components/fields/checkbox';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe('CheckboxField', () => {
    it('gives a label alone the whole row, and not one with a helper text', () => {
        const row = () => screen.getByRole('checkbox').closest('[data-slot="field"]')!.classList.contains('choice-row');
        controlled(true, (props) => <CheckboxField component={base} {...props} />);
        expect(row()).toBe(true);
        cleanup();
        controlled(true, (props) => <CheckboxField component={{ ...base, helperText: 'On the site.' }} {...props} />);
        expect(row()).toBe(false);
    });
});
