// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TextInputField from '@/components/fields/text-input.svelte';
import { base, controlled } from '@/test/fields';

afterEach(cleanup);

describe("a field's label and helper text", () => {
    it('marks a required field beside its label, for sight and for screen readers alike', () => {
        controlled('', (props) => part(TextInputField, { component: { ...base, required: true }, ...props }));
        const input = screen.getByLabelText('Title', { exact: true });
        expect(input).toHaveProperty('required', true);
        const label = document.querySelector('label[for="title"]')!;
        const mark = label.nextElementSibling!;
        expect(mark.getAttribute('aria-hidden')).toBe('true');
        expect(mark.textContent).toBe('*');
        expect(mark.nextElementSibling?.className).toContain('sr-only');
        expect(mark.nextElementSibling?.textContent).toBe('required');
    });

    it('leaves the mark out when the field opts out, and of an optional field', () => {
        controlled('', (props) =>
            part(TextInputField, { component: { ...base, required: true, withoutRequiredMark: true }, ...props }),
        );
        expect(screen.queryByText('*')).toBeNull();
        cleanup();
        controlled('', (props) => part(TextInputField, { component: base, ...props }));
        expect(screen.queryByText('*')).toBeNull();
    });

    it("shows the server's HTML for a Markdown hint and helper text, in the hint's color", () => {
        const component = {
            ...base,
            hintHtml: 'Starts with <code>https://</code>',
            hintColor: 'warning' as const,
            helperTextHtml: 'See <a href="https://theforge.test/style">the style guide</a>.',
        };
        controlled('', (props) => part(TextInputField, { component, ...props }));
        const hint = document.getElementById('title-hint')!;
        expect(hint.querySelector('code')?.textContent).toBe('https://');
        expect(hint.className).toContain('color-warning');
        const description = document.getElementById('title-description')!;
        expect(description.querySelector('a')?.getAttribute('href')).toBe('https://theforge.test/style');
    });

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

    it("gives the hint's icon a tooltip that the keyboard reaches", async () => {
        const component = { ...base, hintIcon: 'info' as const, hintIconTooltip: 'Shown in search results.' };
        controlled('', (props) => part(TextInputField, { component, ...props }));
        const trigger = document.getElementById('title-hint')!.querySelector('button')!;
        await fireEvent.focus(trigger);
        expect(await screen.findByText('Shown in search results.')).toBeTruthy();
    });

    it('shows its slots after the label and under the input, and counts the characters it holds', async () => {
        const component = {
            ...base,
            maxLength: 10,
            afterLabel: [{ type: 'text' as const, text: 'Public', icon: 'globe' as const }],
            belowContent: [{ type: 'characterCount' as const }],
        };
        const { set } = controlled('Rust', (props) => part(TextInputField, { component, ...props }));
        expect(screen.getByText('Public')).toBeTruthy();
        expect(screen.getByText('4 / 10')).toBeTruthy();
        await set('Rust and Laravel');
        const count = screen.getByText('16 / 10');
        expect(count.className).toContain('text-destructive');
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
