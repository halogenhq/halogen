// @vitest-environment jsdom
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { cleanup } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import BareOneTimeCodeInputField from '@/components/fields/one-time-code-input.vue';
import { base, controlled, framed } from '@/test/fields';

const OneTimeCodeInputField = framed(BareOneTimeCodeInputField);

afterEach(cleanup);

describe('OneTimeCodeInputField', () => {
    it('shows a slot per digit, asks for a received code, and writes the digits alone', async () => {
        const component = { ...base, length: 4, nullable: true };
        const { onChange } = controlled('', (props) => h(OneTimeCodeInputField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('autocomplete')).toBe('one-time-code');
        expect(input.getAttribute('inputmode')).toBe('numeric');
        expect(document.querySelectorAll('[data-slot="otp-input-slot"]')).toHaveLength(4);
        await fireEvent.input(input, { target: { value: '12a' } });
        expect(onChange).not.toHaveBeenCalled();
        await fireEvent.input(input, { target: { value: '123' } });
        expect(onChange).toHaveBeenLastCalledWith('123');
        await fireEvent.input(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('submits its form once every digit is in, when it asks to', async () => {
        const submit = vi.fn((event: Event) => event.preventDefault());
        const component = { ...base, length: 6, submitOnCompletion: true };
        controlled('', (props) => h('form', { onSubmit: submit }, [h(OneTimeCodeInputField, { component, ...props })]));
        const input = screen.getByLabelText('Title');
        await fireEvent.input(input, { target: { value: '12345' } });
        expect(submit).not.toHaveBeenCalled();
        await fireEvent.input(input, { target: { value: '123456' } });
        await waitFor(() => expect(submit).toHaveBeenCalledOnce());
    });
});
