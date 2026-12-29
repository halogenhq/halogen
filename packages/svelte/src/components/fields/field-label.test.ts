// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TextInputField from '@/components/fields/text-input.svelte';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe("a field's label and helper text", () => {
    it("ends the helper text's row with the character count", () => {
        const component = {
            ...base,
            maxLength: 10,
            helperText: 'Shown in search results.',
            belowContent: [{ type: 'characterCount' as const }],
        };
        controlled('Rust', (props) => part(TextInputField, { component, ...props }));
        const helper = screen.getByText('Shown in search results.');
        expect(helper.nextElementSibling!.textContent).toBe('4 / 10');
        expect(screen.getAllByText('4 / 10')).toHaveLength(1);
    });
});
