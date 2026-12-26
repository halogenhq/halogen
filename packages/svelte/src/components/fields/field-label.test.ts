// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TextInputField from '@/components/fields/text-input.svelte';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe("a field's label and helper text", () => {
    // A hint held to one line's height spilt over the control once a phone wrapped it, pushed to the row's end.
    it('wraps a hint that its label leaves no room for under the label, from its start, growing the row', () => {
        controlled('', (props) => part(TextInputField, { component: { ...base, hint: 'Follows the name' }, ...props }));
        const note = document.getElementById('title-hint')!.parentElement!;
        const row = note.parentElement!;
        expect(row.className.split(' ')).toEqual(expect.arrayContaining(['flex-wrap', 'justify-between']));
        expect(note.className.split(' ')).toEqual(expect.arrayContaining(['flex-wrap', 'min-h-5']));
        expect(note.className.split(' ')).not.toContain('ms-auto');
        expect(note.className.split(' ')).not.toContain('h-5');
        expect(row.firstElementChild!.querySelector('label')?.textContent).toBe('Title');
    });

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
