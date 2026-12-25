// @vitest-environment jsdom
import { cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { OneTimeCodeInputField as BareOneTimeCodeInputField } from '@/components/fields/one-time-code-input';
import { base, controlled, framed } from '@/test/fields';

const OneTimeCodeInputField = framed(BareOneTimeCodeInputField);

afterEach(cleanup);

describe('OneTimeCodeInputField', () => {
    it('shows a slot per digit, asks for a received code, and writes the digits alone', () => {
        const component = { ...base, length: 4, nullable: true };
        const { onChange } = controlled('', (props) => <OneTimeCodeInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('autocomplete')).toBe('one-time-code');
        expect(input.getAttribute('inputmode')).toBe('numeric');
        expect(document.querySelectorAll('[data-slot="otp-input-slot"]')).toHaveLength(4);
        fireEvent.input(input, { target: { value: '12a' } });
        expect(onChange).not.toHaveBeenCalled();
        fireEvent.input(input, { target: { value: '123' } });
        expect(onChange).toHaveBeenLastCalledWith('123');
        fireEvent.input(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('submits its form once every digit is in, when it asks to', async () => {
        const submit = vi.fn((event: Event) => event.preventDefault());
        const component = { ...base, length: 6, submitOnCompletion: true };
        controlled('', (props) => (
            <form onSubmit={(event) => submit(event.nativeEvent)}>
                <OneTimeCodeInputField component={component} {...props} />
            </form>
        ));
        const input = screen.getByLabelText('Title');
        fireEvent.input(input, { target: { value: '12345' } });
        expect(submit).not.toHaveBeenCalled();
        fireEvent.input(input, { target: { value: '123456' } });
        await waitFor(() => expect(submit).toHaveBeenCalledOnce());
    });
});
