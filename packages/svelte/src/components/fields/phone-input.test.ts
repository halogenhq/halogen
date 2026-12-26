// @vitest-environment jsdom
import type { PhoneInput } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent, textOf } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import BarePhoneInputField from '@/components/fields/phone-input.svelte';
import { base, controlled, framed } from '@/test/fields';

const PhoneInputField = framed(BarePhoneInputField);

afterEach(cleanup);

const draw = (value: string | null, extra: Partial<PhoneInput> = {}, state = {}) => {
    const written = controlled(
        value,
        (props) => part(PhoneInputField, { component: { ...base, nullable: true, ...extra }, ...props }),
        state,
    );
    return { ...written, input: screen.getByRole<HTMLInputElement>('textbox', { name: 'Title' }) };
};
const type = (input: HTMLInputElement, value: string) => fireEvent.input(input, value);
const countryButton = (name: RegExp | string) => screen.getByRole('button', { name });

describe('PhoneInputField', () => {
    it('writes a national number of the default country in E.164, and groups it once the user leaves', async () => {
        const { input, onChange } = draw(null, { defaultCountry: 'VN' });
        expect(input.type).toBe('tel');
        expect(input.autocomplete).toBe('tel');
        await type(input, '02438260199');
        expect(onChange).toHaveBeenLastCalledWith('+842438260199');
        expect(input.value).toBe('02438260199');
        await fireEvent.blur(input);
        expect(input.value).toBe('+84 24 3826 0199');
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('shows a national number beside its calling code', () => {
        const { input } = draw('+842438260199', { format: 'national' });
        expect(input.value).toBe('024 3826 0199');
        const button = countryButton('Country: Vietnam, VN +84');
        expect(textOf(button)).toBe('VN +84');
        expect(button.querySelector('svg'), 'its chevron').not.toBeNull();
    });

    it('takes the country of a number that the user pastes', async () => {
        const { input, onChange } = draw(null, { defaultCountry: 'VN' });
        await type(input, '+65 6521 1234');
        expect(onChange).toHaveBeenLastCalledWith('+6565211234');
        expect(countryButton('Country: Singapore, SG +65')).toBeTruthy();
    });

    it('reads the digits again for the country that the user picks', async () => {
        const { input, onChange } = draw(null, { countries: ['VN', 'US', 'SG'] });
        await type(input, '(415) 555-2671');
        expect(onChange).toHaveBeenLastCalledWith('(415) 555-2671');
        await fireEvent.click(countryButton('Choose the country'));
        const search = await screen.findByRole('combobox', { name: 'Search countries…' });
        for (const [query, found] of [
            ['+84', 'Vietnam'],
            ['SG', 'Singapore'],
            ['united', 'United States'],
        ]) {
            await fireEvent.input(search, query);
            await waitFor(() => {
                const options = screen.getAllByRole('option');
                expect(options).toHaveLength(1);
                expect(options[0].textContent).toContain(found);
            });
        }
        await fireEvent.click(screen.getByRole('option'));
        expect(onChange).toHaveBeenLastCalledWith('+14155552671');
        expect(input.value).toBe('+1 415 555 2671');
        expect(countryButton('Country: United States, US +1')).toBeTruthy();
    });

    it('starts each search empty, and says when no country matches', async () => {
        draw('+842438260199', { countries: ['VN', 'SG'] });
        await fireEvent.click(countryButton('Country: Vietnam, VN +84'));
        const search = await screen.findByRole<HTMLInputElement>('combobox', { name: 'Search countries…' });
        expect(search.value).toBe('');
        expect(screen.getAllByRole('option')).toHaveLength(2);
        await fireEvent.input(search, 'zz');
        expect(await screen.findByText('No countries found')).toBeTruthy();
    });

    it('writes null for an empty number of a nullable column, and a text that is no number as it is', async () => {
        const { input, onChange } = draw('+842438260199');
        await type(input, 'call me');
        expect(onChange).toHaveBeenLastCalledWith('call me');
        await fireEvent.blur(input);
        expect(input.value).toBe('call me');
        await type(input, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('shows a value from elsewhere, as a reset writes it', async () => {
        const { input, set } = draw('+842438260199');
        await type(input, '+65 6521 1234');
        await set('+842438260199');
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
