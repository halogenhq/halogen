// @vitest-environment jsdom
import type { PhoneInput } from '@halogenhq/core';
import { cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { PhoneInputField as BarePhoneInputField } from '@/components/fields/phone-input';
import { base, controlled, framed } from '@/test/fields';

const PhoneInputField = framed(BarePhoneInputField);

afterEach(cleanup);

const draw = (value: string | null, extra: Partial<PhoneInput> = {}, state = {}) => {
    const written = controlled(
        value,
        (props) => <PhoneInputField component={{ ...base, nullable: true, ...extra }} {...props} />,
        state,
    );
    return { ...written, input: screen.getByRole<HTMLInputElement>('textbox', { name: 'Title' }) };
};
const type = (input: HTMLInputElement, value: string) => fireEvent.change(input, { target: { value } });
const countryButton = (name: RegExp | string) => screen.getByRole('button', { name });

describe('PhoneInputField', () => {
    it('writes a national number of the default country in E.164, and groups it once the user leaves', () => {
        const { input, onChange } = draw(null, { defaultCountry: 'VN' });
        expect(input.type).toBe('tel');
        expect(input.autocomplete).toBe('tel');
        type(input, '02438260199');
        expect(onChange).toHaveBeenLastCalledWith('+842438260199');
        expect(input.value).toBe('02438260199');
        fireEvent.blur(input);
        expect(input.value).toBe('+84 24 3826 0199');
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('shows a national number beside its calling code', () => {
        const { input } = draw('+842438260199', { format: 'national' });
        expect(input.value).toBe('024 3826 0199');
        expect(countryButton('Country: Vietnam, VN +84').textContent).toBe('VN +84');
    });

    it('takes the country of a number that the user pastes', () => {
        const { input, onChange } = draw(null, { defaultCountry: 'VN' });
        type(input, '+65 6521 1234');
        expect(onChange).toHaveBeenLastCalledWith('+6565211234');
        expect(countryButton('Country: Singapore, SG +65')).toBeTruthy();
    });

    it('reads the digits again for the country that the user picks', async () => {
        const { input, onChange } = draw(null, { countries: ['VN', 'US', 'SG'] });
        type(input, '(415) 555-2671');
        expect(onChange).toHaveBeenLastCalledWith('(415) 555-2671');
        fireEvent.click(countryButton('Choose the country'));
        const search = await screen.findByRole('combobox', { name: 'Search countries…' });
        for (const [query, found] of [
            ['+84', 'Vietnam'],
            ['SG', 'Singapore'],
            ['united', 'United States'],
        ]) {
            fireEvent.change(search, { target: { value: query } });
            await waitFor(() => {
                const options = screen.getAllByRole('option');
                expect(options).toHaveLength(1);
                expect(options[0].textContent).toContain(found);
            });
        }
        fireEvent.click(screen.getByRole('option'));
        expect(onChange).toHaveBeenLastCalledWith('+14155552671');
        expect(input.value).toBe('+1 415 555 2671');
        expect(countryButton('Country: United States, US +1')).toBeTruthy();
    });

    it('starts each search empty, and says when no country matches', async () => {
        draw('+842438260199', { countries: ['VN', 'SG'] });
        fireEvent.click(countryButton('Country: Vietnam, VN +84'));
        const search = await screen.findByRole<HTMLInputElement>('combobox', { name: 'Search countries…' });
        expect(search.value).toBe('');
        expect(screen.getAllByRole('option')).toHaveLength(2);
        fireEvent.change(search, { target: { value: 'zz' } });
        expect(await screen.findByText('No countries found')).toBeTruthy();
    });

    it('writes null for an empty number of a nullable column, and a text that is no number as it is', () => {
        const { input, onChange } = draw('+842438260199');
        type(input, 'call me');
        expect(onChange).toHaveBeenLastCalledWith('call me');
        fireEvent.blur(input);
        expect(input.value).toBe('call me');
        type(input, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('shows a value from elsewhere, as a reset writes it', () => {
        const { input, set } = draw('+842438260199');
        type(input, '+65 6521 1234');
        set('+842438260199');
        expect(input.value).toBe('+84 24 3826 0199');
        expect(countryButton('Country: Vietnam, VN +84')).toBeTruthy();
    });

    it('names the country without a picker where the user can’t change it', () => {
        draw('+842438260199', { readOnly: true });
        expect(screen.queryByRole('button')).toBeNull();
        expect(screen.getByText('Country: Vietnam, VN +84')).toBeTruthy();
        cleanup();
        draw(null, { countries: ['VN'], defaultCountry: 'VN' });
        expect(screen.queryByRole('button')).toBeNull();
    });
});
