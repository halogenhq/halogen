// @vitest-environment jsdom
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import BareOneTimeCodeInputField from '@/components/fields/one-time-code-input.svelte';
import { base, controlled, framed } from '@/test/fields';

const OneTimeCodeInputField = framed(BareOneTimeCodeInputField);

afterEach(cleanup);

describe('OneTimeCodeInputField', () => {
    it('shows a slot per digit, asks for a received code, and writes the digits alone', async () => {
        const component = { ...base, length: 4, nullable: true };
        const { onChange } = controlled('', (props) => part(OneTimeCodeInputField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('autocomplete')).toBe('one-time-code');
        expect(input.getAttribute('inputmode')).toBe('numeric');
        expect(document.querySelectorAll('[data-slot="otp-input-slot"]')).toHaveLength(4);
        await fireEvent.input(input, '12a');
        expect(onChange).not.toHaveBeenCalled();
        await fireEvent.input(input, '123');
        expect(onChange).toHaveBeenLastCalledWith('123');
        await fireEvent.input(input, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('submits its form once every digit is in, when it asks to', async () => {
        const submit = vi.fn((event: Event) => event.preventDefault());
        const component = { ...base, length: 6, submitOnCompletion: true };
        controlled('', (props) =>
            part('form', { onsubmit: submit }, [part(OneTimeCodeInputField, { component, ...props })]),
        );
        const input = screen.getByLabelText('Title');
        await fireEvent.input(input, '12345');
        expect(submit).not.toHaveBeenCalled();
        await fireEvent.input(input, '123456');
        await waitFor(() => expect(submit).toHaveBeenCalledOnce());
    });
});
