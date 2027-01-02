import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it, vi } from 'vitest';
import { formPage } from './form-page';
import {
    announced,
    blur,
    click,
    described,
    find,
    focus,
    get,
    inVietnamese,
    labelled,
    layOutInputGroups,
    press,
    said,
    sayVietnamese,
    type,
} from './harness';
import type { Mount } from './scene';

const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

const names = () => screen.getAllByRole('option').map(said);

const checked = (control: Element) => control.getAttribute('aria-checked');

// Moves what `handle` holds with the keys, and drops it.
async function carry(handle: HTMLElement, key: string) {
    await press(handle, ' ');
    await press(handle, key);
    await press(handle, ' ');
}

export type FieldsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each way that a user fills in a field: what the field shows of its value, what it takes,
// and what the form sends of it once the user saves. The page has no server, so the suite reads the save that the panel
// asks Inertia's router for, and answers a field's own requests through Inertia's HTTP client, both of which every
// renderer's adapter shares. Each test fails as `runCorpus`'s do, on a console error or an axe violation.
export function runFields({ mount }: FieldsOptions): void {
    describe('a field', { timeout: 20_000 }, () => {
        const form = formPage(mount);

        describe('of text', () => {
            const text = { component: 'TextInput' };

            it('shows the value, writes the text, and shows a value written elsewhere', async () => {
                await form.field(text, 'Hello');
                const input = await labelled('Title');
                expect(input.value).toBe('Hello');
                await type(input, 'Hello!');
                expect(await form.written()).toBe('Hello!');
                await form.set({ title: 'Reset' });
                await waitFor(() => expect(input.value).toBe('Reset'));
                await form.audit();
            });

            it('writes null for an empty text of a nullable column', async () => {
                await form.field({ ...text, nullable: true }, 'a');
                const input = await labelled('Title');
                await type(input, '');
                expect(input.value).toBe('');
                expect(await form.written()).toBeNull();
                await form.audit();
            });

            it('says that it is read-only or disabled', async () => {
                const states = async (field: object) => {
                    await form.field({ ...text, ...field }, 'Hello');
                    const { readOnly, disabled } = await labelled('Title');
                    await form.clear();
                    return { readOnly, disabled };
                };
                expect(await states({})).toEqual({ readOnly: false, disabled: false });
                expect(await states({ readOnly: true })).toEqual({ readOnly: true, disabled: false });
                expect(await states({ disabled: true })).toEqual({ readOnly: false, disabled: true });
                expect(await states({ disabled: true, prefix: '/' })).toEqual({ readOnly: false, disabled: true });
            });

            it('is described by its helper text and its error', async () => {
                await form.field({ ...text, helperText: 'Shown in lists.' }, '');
                await form.refused({ title: 'Too short.' });
                const input = await labelled('Title');
                expect(input.getAttribute('aria-invalid')).toBe('true');
                expect(described(input)).toBe('Shown in lists. Too short.');
                await form.audit();
            });

            it("types a pattern mask's fixed characters and drops what its slots don't take", async () => {
                await form.field({ ...text, mask: { pattern: 'ISSN 9999-9999' } }, '');
                await type(await labelled('Title'), '1234x5678');
                expect(await form.written()).toBe('ISSN 1234-5678');
            });

            it('offers its suggestions, capitalizes as it asks, and fills in what the browser knows', async () => {
                await form.field(
                    {
                        ...text,
                        datalist: ['Hà Nội', 'Đà Nẵng'],
                        autocapitalize: 'words',
                        autocomplete: 'address-level2',
                    },
                    '',
                );
                const input = await labelled('Title');
                expect(input.getAttribute('autocapitalize')).toBe('words');
                expect(input.getAttribute('autocomplete')).toBe('address-level2');
                expect(Array.from(input.list!.options, ({ value }) => value)).toEqual(['Hà Nội', 'Đà Nẵng']);
                await form.audit();
            });

            it('copies its value with the button after it, which an empty input leaves out', async () => {
                const writeText = vi.fn(async () => {});
                Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
                await form.field({ ...text, copyable: true }, 'hlg_123');
                await click(await get('button', 'Copy Title'));
                await find({ text: 'Copied to the clipboard' });
                expect(writeText).toHaveBeenCalledWith('hlg_123');
                const input = await labelled('Title');
                await type(input, '');
                expect(screen.queryByRole('button', { name: 'Copy Title' })).toBeNull();
                expect(await labelled('Title'), 'the input stays where it is').toBe(input);
            });

            it('inserts a merge tag at the caret, where the user types on', async () => {
                const tagged = { ...text, mergeTags: [{ name: 'first_name', label: 'First name' }] };
                await form.field(tagged, 'Hi !');
                const input = await labelled('Title');
                input.setSelectionRange(3, 3);
                await click(await get('button', 'Insert a merge tag'));
                await click(await get('menuitem', 'First name'));
                await waitFor(() => expect(document.activeElement).toBe(input));
                expect(input.selectionStart).toBe('Hi {{ first_name }}'.length);
                await form.audit();
                expect(await form.written()).toBe('Hi {{ first_name }}!');
                await form.clear();

                await form.field({ ...tagged, readOnly: true }, 'Hi');
                await labelled('Title');
                expect(screen.queryByRole('button', { name: 'Insert a merge tag' })).toBeNull();
            });

            it('opens its merge tags on its whole box', async () => {
                await form.field({ ...text, mergeTags: [{ name: 'first_name', label: 'First name' }] }, 'Hi');
                const width = layOutInputGroups();
                await click(await get('button', 'Insert a merge tag'));
                expect((await get('menu')).style.getPropertyValue('--anchor-width')).toBe(width);
            });

            it('takes a password, and reveals it on demand', async () => {
                await form.field({ ...text, type: 'password', revealable: true }, '');
                const input = await labelled('Title');
                expect(input.type).toBe('password');
                expect(input.getAttribute('autocomplete')).toBe('new-password');
                await type(input, 'secret');
                const toggle = await get('button', 'Show password');
                await click(toggle);
                expect([input.type, toggle.getAttribute('aria-pressed')]).toEqual(['text', 'true']);
                await click(toggle);
                expect([input.type, toggle.getAttribute('aria-pressed')]).toEqual(['password', 'false']);
                expect(await form.written()).toBe('secret');
                await form.audit();
                await form.clear();

                await form.field({ ...text, type: 'password' }, '');
                await labelled('Title');
                expect(screen.queryByRole('button', { name: 'Show password' })).toBeNull();
            });

            it('shows the value of a textarea and writes the text, or null once a nullable one is cleared', async () => {
                await form.field({ component: 'Textarea', nullable: true, cols: 60, withoutGrammarly: true }, 'Body');
                const textarea = await labelled<HTMLTextAreaElement>('Title');
                expect([textarea.value, textarea.cols]).toEqual(['Body', 60]);
                expect(textarea.getAttribute('data-gramm')).toBe('false');
                await type(textarea, 'Body text');
                expect(await form.written()).toBe('Body text');
                await type(textarea, '');
                expect(await form.written()).toBeNull();
                await form.audit();
            });
        });

        describe('of a number', () => {
            const integer = { component: 'TextInput', type: 'number', inputMode: 'numeric' };
            const decimal = { ...integer, inputMode: 'decimal' };
            const vietnam = { props: { page: inVietnamese } };

            it('writes a number, or null when empty, and steps it with the arrow keys within its bounds', async () => {
                await form.field({ ...integer, minValue: 0, maxValue: 600, step: 5 }, 3);
                const input = await labelled('Title');
                expect([input.value, input.type, input.getAttribute('inputmode')]).toEqual(['3', 'text', 'numeric']);
                await type(input, '12');
                expect(await form.written()).toBe(12);
                await press(input, 'ArrowUp');
                expect(input.value).toBe('15');
                expect(await form.written()).toBe(15);
                await type(input, '');
                expect(await form.written()).toBeNull();
                await form.audit();
            });

            it('steps a number that arrives as text, and leaves digits that a step would round', async () => {
                await form.field({ ...integer, minValue: 1 }, '12.50');
                await press(await labelled('Title'), 'ArrowUp');
                expect(await form.written()).toBe(13);
                await form.clear();

                await form.field({ ...integer, minValue: 1 }, '9007199254740993');
                await press(await labelled('Title'), 'ArrowUp');
                expect(await form.written()).toBe('9007199254740993');
            });

            it('keeps the text as typed, and shows a value written elsewhere', async () => {
                await form.field(decimal);
                const input = await labelled('Title');
                await type(input, '1.50');
                expect(await form.written()).toBe(1.5);
                expect(input.value).toBe('1.50');
                await form.clear();

                await form.field(decimal);
                await form.set({ title: 7 });
                await waitFor(async () => expect((await labelled('Title')).value).toBe('7'));
            });

            it("reads the panel's formatting locale, and writes the text that it can't read, never a zero", async () => {
                await form.field(decimal, 2.25, vietnam);
                const input = await labelled('Title');
                expect(input.value).toBe('2,25');
                await type(input, '1,5');
                expect(await form.written()).toBe(1.5);
                await type(input, 'abc');
                expect(await form.written()).toBe('abc');
            });

            it("writes a whole number beyond a double's exact range as its digits, and keeps what was typed", async () => {
                await form.field(integer, null, vietnam);
                const input = await labelled('Title');
                await type(input, '9.007.199.254.740.993');
                expect(input.value).toBe('9.007.199.254.740.993');
                expect(await form.written()).toBe('9007199254740993');
            });

            it("groups an amount of money in the locale, beside its currency's symbol", async () => {
                const price = { ...integer, currency: 'VND' };
                await form.field(price, 150000, vietnam);
                const input = await labelled('Title');
                expect(input.value).toBe('150.000');
                await find({ text: '₫' });
                await type(input, '2500000');
                await blur(input);
                expect(input.value).toBe('2.500.000');
                expect(await form.written()).toBe(2500000);
                await form.clear();

                await form.field(price, 2500000);
                expect((await labelled('Title')).value).toBe('2,500,000');
                await form.audit();
            });

            it.each([
                {
                    currency: 'USD',
                    shown: '19.99',
                    typed: '1,250.5',
                    written: 125050,
                    left: '1,250.50',
                    next: '1,251.00',
                },
                {
                    currency: 'JPY',
                    shown: '1,999',
                    typed: '12500',
                    written: 12500,
                    left: '12,500',
                    next: '12,501',
                },
                {
                    currency: 'KWD',
                    shown: '1.999',
                    typed: '12.5',
                    written: 12500,
                    left: '12.500',
                    next: '13.000',
                },
            ])('shows and reads an amount of $currency that the column keeps in its minor unit', async (amount) => {
                await form.field({ ...integer, currency: amount.currency, minorUnits: true, minValue: 0 }, 1999);
                const input = await labelled('Title');
                expect(input.value).toBe(amount.shown);
                expect(input.getAttribute('aria-valuenow')).toBe(amount.shown.replace(',', ''));
                expect(await form.written()).toBe(1999);
                await type(input, amount.typed);
                expect(await form.written()).toBe(amount.written);
                await blur(input);
                expect(input.value).toBe(amount.left);
                await press(input, 'ArrowUp');
                expect(input.value).toBe(amount.next);
                await form.audit();
            });

            it('groups the thousands of a money mask with its own separators whatever the locale', async () => {
                const money = { thousands: ',', decimal: '.', precision: 0 };
                await form.field({ ...integer, mask: { money } }, 150000, vietnam);
                const input = await labelled('Title');
                expect([input.value, input.getAttribute('inputmode')]).toEqual(['150,000', 'numeric']);
                await type(input, '1250000');
                await blur(input);
                expect(input.value).toBe('1,250,000');
                expect(await form.written()).toBe(1250000);
                await type(input, '9007199254740993');
                await blur(input);
                expect(input.value).toBe('9,007,199,254,740,993');
                expect(await form.written()).toBe('9007199254740993');
                await type(input, '');
                expect(await form.written()).toBeNull();
            });

            it('moves the thumb of a slider by its step', async () => {
                await form.field({ component: 'Slider', label: 'Rating', minValue: 0, maxValue: 10, step: 2 }, 4);
                const thumb = await get<HTMLInputElement>('slider', 'Rating');
                expect(thumb.value).toBe('4');
                expect(screen.getByText('4')).toBeTruthy();
                await press(thumb, 'ArrowRight');
                expect(await form.written()).toBe(6);
                await form.audit();
            });

            it("starts an empty slider at the minimum and names each end of a range's thumbs", async () => {
                const slider = { component: 'Slider', label: 'Rating', minValue: 0, maxValue: 10, step: 2 };
                await form.field({ ...slider, range: true });
                const low = await get<HTMLInputElement>('slider', 'Low end of Rating');
                const high = await get<HTMLInputElement>('slider', 'High end of Rating');
                expect([low.value, high.value]).toEqual(['0', '10']);
                await press(high, 'ArrowLeft');
                expect(await form.written()).toEqual([0, 8]);
                await form.audit();
            });
        });

        describe('of a phone number', () => {
            const phone = { component: 'PhoneInput', nullable: true };
            const input = () => get<HTMLInputElement>('textbox', 'Title');

            it('writes a national number of the default country in E.164, and groups it once the user leaves', async () => {
                await form.field({ ...phone, defaultCountry: 'VN' });
                const number = await input();
                expect([number.type, number.autocomplete]).toEqual(['tel', 'tel']);
                await type(number, '02438260199');
                expect(number.value).toBe('02438260199');
                await blur(number);
                expect(number.value).toBe('+84 24 3826 0199');
                expect(await form.written()).toBe('+842438260199');
                await form.audit();
            });

            it('shows a national number beside its calling code', async () => {
                await form.field({ ...phone, format: 'national' }, '+842438260199');
                expect((await input()).value).toBe('024 3826 0199');
                expect(said(await get('button', 'Country: Vietnam, VN +84'))).toBe('VN +84');
            });

            it('takes the country of a number that the user pastes', async () => {
                await form.field({ ...phone, defaultCountry: 'VN' });
                await type(await input(), '+65 6521 1234');
                await get('button', 'Country: Singapore, SG +65');
                expect(await form.written()).toBe('+6565211234');
            });

            it('reads the digits again for the country that the user picks', async () => {
                await form.field({ ...phone, countries: ['VN', 'US', 'SG'] });
                const number = await input();
                await type(number, '(415) 555-2671');
                expect(await form.written()).toBe('(415) 555-2671');
                await click(await get('button', 'Choose the country'));
                const search = await get('combobox', 'Search countries…');
                for (const [query, found] of [
                    ['+84', 'Vietnam'],
                    ['SG', 'Singapore'],
                    ['united', 'United States'],
                ]) {
                    await type(search, query);
                    await waitFor(() => {
                        expect(screen.getAllByRole('option')).toHaveLength(1);
                        expect(names()[0]).toContain(found);
                    });
                }
                await click(screen.getByRole('option'));
                expect(number.value).toBe('+1 415 555 2671');
                await get('button', 'Country: United States, US +1');
                expect(await form.written()).toBe('+14155552671');
            });

            it('starts each search empty, and says when no country matches', async () => {
                await form.field({ ...phone, countries: ['VN', 'SG'] }, '+842438260199');
                await click(await get('button', 'Country: Vietnam, VN +84'));
                const search = await get<HTMLInputElement>('combobox', 'Search countries…');
                expect(search.value).toBe('');
                expect(screen.getAllByRole('option')).toHaveLength(2);
                await type(search, 'zz');
                await find({ text: 'No countries found' });
            });

            it('writes null for an empty number, and a text that is no number as it is', async () => {
                await form.field(phone, '+842438260199');
                const number = await input();
                await type(number, 'call me');
                await blur(number);
                expect(number.value).toBe('call me');
                expect(await form.written()).toBe('call me');
                await type(number, '');
                expect(await form.written()).toBeNull();
            });

            it('names the country without a picker where the user can’t change it', async () => {
                const picker = () => screen.queryByRole('button', { name: /country/i });
                await form.field({ ...phone, readOnly: true }, '+842438260199');
                await find({ text: 'Country: Vietnam, VN +84' });
                expect(picker()).toBeNull();
                await form.clear();
                await form.field({ ...phone, countries: ['VN'], defaultCountry: 'VN' });
                await input();
                expect(picker()).toBeNull();
            });
        });

        describe('of a code or a color', () => {
            it('asks for a received code, and writes its digits alone', async () => {
                await form.field({ component: 'OneTimeCodeInput', length: 4, nullable: true }, '');
                const input = await labelled('Title');
                expect(input.getAttribute('autocomplete')).toBe('one-time-code');
                expect(input.getAttribute('inputmode')).toBe('numeric');
                await type(input, '12a');
                expect(await form.written()).not.toBe('12a');
                await type(input, '123');
                expect(await form.written()).toBe('123');
                await type(input, '');
                expect(await form.written()).toBeNull();
                await form.audit();
            });

            it('submits its form once every digit of a code is in, when it asks to', async () => {
                await form.field({ component: 'OneTimeCodeInput', length: 6, submitOnCompletion: true }, '');
                const input = await labelled('Title');
                await type(input, '12345');
                expect(form.visits).toEqual([]);
                await type(input, '123456');
                await waitFor(() => expect(form.visits.map(({ data }) => data)).toMatchObject([{ title: '123456' }]));
            });

            it('writes the typed color, and null when a nullable column is cleared by its button', async () => {
                await form.field({ component: 'ColorPicker', nullable: true }, '#FFF');
                const input = await get<HTMLInputElement>('textbox', 'Title');
                await type(input, '#f59e0b');
                expect(await form.written()).toBe('#f59e0b');
                await click(await get('button', 'Clear the color'));
                expect(input.value).toBe('');
                expect(screen.queryByRole('button', { name: 'Clear the color' })).toBeNull();
                expect(await form.written()).toBeNull();
                await form.audit();
            });

            it("picks one of its swatches in the field's format", async () => {
                await form.field({ component: 'ColorPicker', format: 'rgb', swatches: ['#2563eb', '#16a34a'] }, '');
                await click(await get('button', 'Pick a color'));
                const swatches = await get('listbox', 'Suggested colors');
                await click(within(swatches).getAllByRole('option')[1]);
                expect(await form.written()).toBe('rgb(22 163 74)');
            });
        });

        describe('of a yes or a no', () => {
            it('checks a checkbox', async () => {
                await form.field({ component: 'Checkbox' }, true);
                const checkbox = await get('checkbox', 'Title');
                expect(checked(checkbox)).toBe('true');
                await click(checkbox);
                expect(checked(checkbox)).toBe('false');
                expect(await form.written()).toBe(false);
                await form.audit();
            });

            it('turns a toggle on, which is required when it must be accepted', async () => {
                await form.field({ component: 'Toggle', accepted: true }, false);
                const toggle = await get('switch', 'Title');
                expect([checked(toggle), toggle.getAttribute('aria-required')]).toEqual(['false', 'true']);
                await click(toggle);
                expect(checked(toggle)).toBe('true');
                expect(await form.written()).toBe(true);
                await form.audit();
            });

            it("writes a boolean from a boolean radio, toggle buttons and a select, in the panel's words", async () => {
                await form.field({ component: 'Radio', boolean: true }, true);
                expect(checked(await get('radio', 'Yes'))).toBe('true');
                await click(await get('radio', 'No'));
                expect(await form.written()).toBe(false);
                await form.clear();

                await form.field({ component: 'ToggleButtons', boolean: true }, true);
                await click(await get('button', 'No'));
                expect(await form.written()).toBe(false);
                await form.clear();

                await form.field({ component: 'Select', boolean: true }, true);
                const select = await get('combobox', 'Title');
                expect(select.textContent).toContain('Yes');
                await click(select);
                await click(await get('option', 'No'));
                expect(await form.written()).toBe(false);
            });
        });

        describe('of radios', () => {
            const radio = { component: 'Radio', options };

            it('checks the value and writes the chosen option', async () => {
                await form.field(radio, 'draft');
                expect(checked(await get('radio', 'Draft'))).toBe('true');
                await click(await get('radio', 'Published'));
                expect(checked(await get('radio', 'Published'))).toBe('true');
                expect(await form.written()).toBe('published');
                await form.audit();
            });

            it('describes an option under its label, and keeps a disabled one from being checked', async () => {
                await form.field(
                    { ...radio, descriptions: { published: 'Readers can see it.' }, disabledOptions: ['published'] },
                    'draft',
                );
                const published = await get('radio', 'Published');
                expect(described(published)).toBe('Readers can see it.');
                expect(described(await get('radio', 'Draft'))).toBe('');
                expect(published.getAttribute('aria-disabled')).toBe('true');
                await click(published);
                expect(await form.written()).toBe('draft');
                await form.audit();
            });

            it('chooses from anywhere on a card, which its title alone names', async () => {
                const cards = { cards: true, icons: { draft: 'pencil' }, descriptions: { published: 'Everyone.' } };
                await form.field({ ...radio, ...cards }, 'draft');
                expect(described(await get('radio', 'Published'))).toBe('Everyone.');
                expect((await get('radio', 'Draft')).closest('label')?.querySelector('svg')).not.toBeNull();
                await form.audit();
                await click(screen.getByText('Everyone.'));
                expect(await form.written()).toBe('published');
            });
        });

        describe('of toggle buttons', () => {
            const buttons = { component: 'ToggleButtons', options };
            const pressed = async (name: string) => (await get('button', name)).getAttribute('aria-pressed');

            it("presses the chosen option's button and writes another, keeping a choice on a required column", async () => {
                await form.field(buttons, 'draft');
                expect(await pressed('Draft')).toBe('true');
                await click(await get('button', 'Published'));
                expect(await form.written()).toBe('published');
                await click(await get('button', 'Published'));
                expect(await form.written()).toBe('published');
                await form.audit();
            });

            it('writes null when a nullable choice is pressed again', async () => {
                await form.field({ ...buttons, nullable: true }, 'draft');
                await click(await get('button', 'Draft'));
                expect(await form.written()).toBeNull();
            });

            it('writes the list of the chosen options when it chooses several', async () => {
                await form.field({ ...buttons, multiple: true }, ['draft']);
                await click(await get('button', 'Published'));
                expect(await form.written()).toEqual(['draft', 'published']);
                await click(await get('button', 'Draft'));
                expect(await form.written()).toEqual(['published']);
            });

            it('names each button that shows its icon alone, with its tooltip, and skips a disabled one', async () => {
                await form.field(
                    {
                        ...buttons,
                        icons: { draft: 'pencil', published: 'globe' },
                        tooltips: { draft: 'Only the staff see it', published: 'Readers see it' },
                        hiddenButtonLabels: true,
                        disabledOptions: ['published'],
                    },
                    'draft',
                );
                await click(await get('button', 'Published'));
                expect(await form.written()).toBe('draft');
                await focus(await get('button', 'Draft'));
                await find({ text: 'Only the staff see it' });
                await form.audit();
            });
        });

        describe('of checkboxes', () => {
            const list = { component: 'CheckboxList', options, bulkToggleable: true };

            it('checks the values and writes the list of the checked options', async () => {
                await form.field(list, ['draft']);
                const draft = await get('checkbox', 'Draft');
                expect(checked(draft)).toBe('true');
                await click(await get('checkbox', 'Published'));
                expect(await form.written()).toEqual(['draft', 'published']);
                await click(draft);
                expect(await form.written()).toEqual(['published']);
                await form.audit();
            });

            it('checks or unchecks every option at once', async () => {
                await form.field(list, ['draft']);
                await click(await get('button', 'Select all'));
                expect(await form.written()).toEqual(['draft', 'published']);
                await click(await get('button', 'Deselect all'));
                expect(await form.written()).toEqual([]);
            });

            it('describes its options, filters them by a search, and keeps a disabled or an extra one unchecked', async () => {
                await form.field(
                    {
                        ...list,
                        options: [...options, { value: 'archived', label: 'Archived' }],
                        searchable: true,
                        descriptions: { published: 'Readers can see it.' },
                        disabledOptions: ['archived'],
                        maxItems: 2,
                    },
                    ['draft'],
                );
                const published = await get('checkbox', 'Published');
                expect(described(published)).toBe('Readers can see it.');
                expect((await get('checkbox', 'Archived')).getAttribute('aria-disabled')).toBe('true');
                await click(published);
                expect(await form.written()).toEqual(['draft', 'published']);
                const search = await get('searchbox', 'Search Title');
                await type(search, 'pub');
                expect(screen.getAllByRole('checkbox').map(checked)).toEqual(['true']);
                await type(search, 'can see');
                expect(screen.getAllByRole('checkbox').map(checked)).toEqual(['true']);
                await type(search, 'zzz');
                expect(announced()).toContain('No options match');
                await form.audit();
            });

            it('shows each group under its heading, and keeps a disabled option as the record holds it', async () => {
                await form.field(
                    {
                        ...list,
                        options: [{ value: 'web', label: 'Website' }],
                        optionGroups: [
                            { label: 'Email', options: [{ value: 'newsletter', label: 'Newsletter' }] },
                            { label: 'Paper', options: [{ value: 'print', label: 'Print' }] },
                        ],
                        disabledOptions: ['print'],
                        searchable: true,
                    },
                    ['print'],
                );
                const print = within(await get('group', 'Paper')).getByRole('checkbox', { name: 'Print' });
                expect([checked(print), print.getAttribute('aria-disabled')]).toEqual(['true', 'true']);
                expect(checked(within(await get('group', 'Email')).getByRole('checkbox'))).toBe('false');
                await click(await get('button', 'Select all'));
                expect(await form.written()).toEqual(['print', 'web', 'newsletter']);
                await click(await get('button', 'Deselect all'));
                expect(await form.written()).toEqual(['print']);
                await type(await get('searchbox'), 'news');
                expect(screen.queryByRole('group', { name: 'Paper' })).toBeNull();
                expect(screen.getAllByRole('checkbox')).toHaveLength(1);
                await type(await get('searchbox'), 'paper');
                expect(await get('checkbox', 'Print')).toBeTruthy();
                expect(screen.getAllByRole('checkbox')).toHaveLength(1);
                await form.audit();
            });

            it('checks or unchecks the options of a group at once, as the search leaves them', async () => {
                await form.field(
                    {
                        ...list,
                        options: [{ value: 'web', label: 'Website' }],
                        optionGroups: [
                            {
                                label: 'Email',
                                options: [
                                    { value: 'newsletter', label: 'Newsletter' },
                                    { value: 'digest', label: 'Weekly digest' },
                                    { value: 'alerts', label: 'Alerts' },
                                ],
                            },
                            { label: 'Paper', options: [{ value: 'print', label: 'Print' }] },
                        ],
                        disabledOptions: ['alerts', 'print'],
                        searchable: true,
                    },
                    ['web', 'digest'],
                );
                expect(screen.queryByRole('button', { name: 'Select all Paper' })).toBeNull();
                await click(await get('button', 'Select all Email'));
                expect(await form.written()).toEqual(['web', 'digest', 'newsletter']);
                await click(await get('button', 'Deselect all Email'));
                expect(await form.written()).toEqual(['web']);
                await type(await get('searchbox'), 'digest');
                await click(await get('button', 'Select all Email'));
                expect(await form.written()).toEqual(['web', 'digest']);
                await form.audit();
            });

            it("loads a relationship's records once, from the field's options", async () => {
                form.answers(({ url }) => (url.includes('/fields/title/options') ? options : []));
                await form.field({ component: 'CheckboxList', relationship: { titleAttribute: 'name' } }, []);
                await click(await get('checkbox', 'Published'));
                expect(await form.written()).toEqual(['published']);
                expect(form.requests).toHaveLength(1);
            });

            it("loads a related value's options for the record, with their groups, descriptions and disabled ones", async () => {
                const policy = (ability: string, label: string) => {
                    const name = `PostPolicy::${ability}`;
                    return { value: name, label, description: name };
                };
                form.answers(() => ({
                    optionGroups: [{ label: 'Posts', options: [policy('update', 'Edit'), policy('delete', 'Delete')] }],
                    disabledOptions: ['PostPolicy::delete'],
                }));
                await form.field({ component: 'CheckboxList', recordOptions: true }, []);
                const group = within(await get('group', 'Posts'));
                const edit = group.getByRole('checkbox', { name: 'Edit' });
                expect(described(edit)).toBe('PostPolicy::update');
                expect(group.getByRole('checkbox', { name: 'Delete' }).getAttribute('aria-disabled')).toBe('true');
                await click(edit);
                expect(await form.written()).toEqual(['PostPolicy::update']);
                expect(form.requests.map(({ url }) => url)).toEqual(['/admin/posts/fields/title/options?record=1']);
            });
        });

        it.each([
            { component: 'Radio', role: 'radio', several: false },
            { component: 'ToggleButtons', role: 'button', several: false },
            { component: 'CheckboxList', role: 'checkbox', several: true },
            { component: 'ToggleButtons', role: 'button', several: true },
        ])(
            'shows a value whose option is gone, to choose again, in $component with several: $several',
            async ({ component, role, several }) => {
                const multiple = several && component === 'ToggleButtons' && { multiple: true };
                const isChosen = (option: Element) =>
                    (option.getAttribute('aria-checked') ?? option.getAttribute('aria-pressed')) === 'true';
                await form.field({ component, options, ...multiple }, several ? ['retired'] : 'retired');
                expect(isChosen(await get(role, 'retired'))).toBe(true);
                await click(await get(role, several ? 'retired' : 'Draft'));
                expect(await form.written()).toEqual(several ? [] : 'draft');
                expect(isChosen(await get(role, 'retired'))).toBe(false);
                await click(await get(role, 'retired'));
                expect(await form.written()).toEqual(several ? ['retired'] : 'retired');
                await form.audit();
            },
        );

        describe.each([
            { component: 'Radio', role: 'radio', several: false },
            { component: 'ToggleButtons', role: 'button', several: false },
            { component: 'CheckboxList', role: 'checkbox', several: true },
            { component: 'ToggleButtons', role: 'button', several: true },
        ])("of another field's options, as $component with several: $several", ({ component, role, several }) => {
            const cities: Record<string, object[]> = {
                '1': [
                    { value: '10', label: 'Paris' },
                    { value: '11', label: 'Lyon' },
                ],
                '2': [{ value: '20', label: 'Berlin' }],
            };
            const country = { component: 'TextInput', name: 'country', label: 'Country', required: false };
            const city = {
                component,
                name: 'title',
                label: 'Title',
                required: false,
                nullable: !several,
                optionsFrom: 'country',
                ...(several && component === 'ToggleButtons' && { multiple: true }),
            };
            const held = (value: string) => (several ? [value] : value);
            const option = (name: string) => screen.queryByRole(role, { name });
            const isOn = (name: string) => {
                const control = option(name);
                return (control?.getAttribute('aria-checked') ?? control?.getAttribute('aria-pressed')) === 'true';
            };
            const isOff = (name: string) => option(name)?.getAttribute('aria-disabled') === 'true';
            const move = async (to: string) => type(await labelled('Country'), to);
            const show = (record?: Record<string, string | string[]>) => form.show([country, city], { record });

            it('asks for that field, then shows every option of its value, and drops a choice that another lacks', async () => {
                form.answers(({ params }) => cities[params?.parent as string] ?? []);
                await show();
                await find({ text: 'Choose Country first' });
                expect(form.requests).toEqual([]);
                await form.audit();
                await move('1');
                await waitFor(() => expect(option('Lyon')).not.toBeNull());
                expect(screen.queryByText('Choose Country first')).toBeNull();
                await click(await get(role, 'Lyon'));
                expect(await form.written()).toEqual(held('11'));
                await form.audit();
                await move('2');
                await waitFor(() => expect(option('Berlin')).not.toBeNull());
                expect(option('Lyon')).toBeNull();
                expect(await form.written()).toEqual(several ? [] : null);
                expect(form.requests.map(({ url, params }) => [url, params?.parent])).toEqual([
                    ['/admin/posts/fields/title/options', '1'],
                    ['/admin/posts/fields/title/options', '2'],
                ]);
                await move('3');
                await find({ text: 'No options found' });
                expect(option('Berlin')).toBeNull();
            });

            it('keeps the choice that the record holds, and says so when the options fail to load', async () => {
                form.answers(({ params }) =>
                    params?.parent === '2' ? Promise.reject(new Error('offline')) : cities[params?.parent as string],
                );
                await show({ country: '1', title: held('10') });
                await waitFor(() => expect(isOn('Paris')).toBe(true));
                expect(isOn('Lyon')).toBe(false);
                await move('2');
                const failed = "Couldn't load the options. Try again.";
                await waitFor(() => expect(screen.getAllByRole('alert').map(said)).toContain(failed));
                expect(option('Paris')).toBeNull();
                expect(await form.written()).toEqual(held('10'));
            });

            it('shows the choice by its label on the page of a record, and lets nobody change it', async () => {
                form.answers(({ params }) => cities[params?.parent as string] ?? []);
                await form.show([country, city], { page: 'view', record: { country: '1', title: held('10') } });
                await waitFor(() => expect(isOn('Paris')).toBe(true));
                expect([isOff('Paris'), isOff('Lyon')]).toEqual([true, true]);
            });

            it.runIf(several)(
                'leaves out a choice that the options lack once the user changes the others',
                async () => {
                    form.answers(({ params }) => cities[params?.parent as string] ?? []);
                    await show({ country: '1', title: ['gone', '10'] });
                    await waitFor(() => expect(isOn('Paris')).toBe(true));
                    expect(await form.written()).toEqual(['gone', '10']);
                    await click(await get(role, 'Lyon'));
                    expect(await form.written()).toEqual(['10', '11']);
                },
            );
        });

        describe('of tags', () => {
            const tags = { component: 'TagsInput' };
            const input = () => get<HTMLInputElement>('combobox', 'Title');

            it('adds a tag on Enter, removes one by its button or Backspace, and skips repeats', async () => {
                await form.field(tags, ['rust']);
                const box = await input();
                await type(box, ' laravel ');
                await press(box, 'Enter');
                expect(box.value).toBe('');
                await type(box, 'rust');
                await press(box, 'Enter');
                expect(await form.written()).toEqual(['rust', 'laravel']);
                await click(await get('button', 'Remove rust'));
                expect(await form.written()).toEqual(['laravel']);
                await type(box, '');
                await press(box, 'Backspace');
                expect(await form.written()).toEqual([]);
                await form.audit();
            });

            it("adds the tags typed or pasted before a text column's separator, and the rest on Tab", async () => {
                await form.field({ ...tags, separator: ',' }, []);
                const box = await input();
                await focus(box);
                await type(box, 'a, b,c');
                expect(box.value).toBe('c');
                await press(box, 'Tab');
                expect(box.value).toBe('');
                expect(await form.written()).toEqual(['a', 'b', 'c']);
            });

            it('keeps the text typed as a tag as the focus leaves, and drops it on Escape', async () => {
                await form.field({ ...tags, suggestions: ['rust', 'laravel'] }, ['rust']);
                const box = await input();
                const leave = async () => focus(await get('button', 'Save changes'));
                await focus(box);
                await type(box, 'axum');
                await leave();
                expect(box.value).toBe('');
                await waitFor(() => expect(announced()).toContain('axum added'));
                await focus(box);
                await type(box, 'tokio');
                await press(box, 'Escape');
                await leave();
                expect(await form.written()).toEqual(['rust', 'axum']);
            });

            it('adds a tag on each of its split keys, shows it after its prefix, and stops at its most', async () => {
                await form.field({ ...tags, splitKeys: [' '], tagPrefix: '#', maxItems: 2 }, ['rust']);
                const box = await input();
                await type(box, 'axum');
                await press(box, ' ');
                expect(screen.getByText('#axum', { exact: false })).toBeTruthy();
                await type(box, 'tokio');
                await press(box, 'Enter');
                expect(await form.written()).toEqual(['rust', 'axum']);
            });

            it('takes no tag but those that it suggests, and says so while the user types', async () => {
                const emptyMessage = 'No topic matches.';
                await form.field(
                    { ...tags, suggestions: ['Rust', 'Ops'], splitKeys: [' '], withoutNewTags: true, emptyMessage },
                    ['cobol'],
                );
                const box = await input();
                await focus(box);
                await type(box, 'zig');
                await find({ text: emptyMessage });
                for (const key of ['Enter', ' ']) {
                    await press(box, key);
                    expect(box.value).toBe('zig');
                }
                await focus(await get('button', 'Save changes'));
                expect(box.value).toBe('');
                await focus(box);
                await type(box, 'rust');
                await press(box, ' ');
                expect(box.value).toBe('');
                await type(box, 'ops');
                await focus(await get('button', 'Save changes'));
                expect(await form.written()).toEqual(['cobol', 'Rust', 'Ops']);
            });

            it('suggests the tags that the server finds as the user types, and takes others too', async () => {
                form.answers(({ params }) => (params?.search === 'ru' ? [{ value: 'Rust', label: 'Rust' }] : []));
                await form.field({ ...tags, searchResults: true, searchDebounce: 0 }, []);
                const box = await input();
                await focus(box);
                await type(box, 'ru');
                await click(await get('option', 'Rust'));
                await type(box, 'zig');
                await press(box, 'Enter');
                expect(await form.written()).toEqual(['Rust', 'zig']);
                expect(form.requests.map(({ url }) => url)).toContain('/admin/posts/fields/title/options?record=1');
            });

            it('moves a tag by the keys on its handle and by its buttons, unless the handle alone does', async () => {
                await form.field({ ...tags, reorderable: true, withoutReorderingButtons: true }, [
                    'rust',
                    'laravel',
                    'inertia',
                ]);
                const handle = await get('button', 'Reorder inertia');
                expect(screen.queryByRole('button', { name: 'Move laravel back' })).toBeNull();
                await carry(handle, 'Home');
                await find({ text: 'Dropped inertia at position 1 of 3' });
                expect(await form.written()).toEqual(['inertia', 'rust', 'laravel']);
                await form.clear();

                await form.field({ ...tags, reorderable: true }, ['rust', 'laravel']);
                const back = await get('button', 'Move rust back');
                expect(back.getAttribute('aria-disabled')).toBe('true');
                await click(back);
                focus(await get('button', 'Move rust forward'));
                await click(document.activeElement!);
                await find({ text: 'Dropped rust at position 2 of 2' });
                expect(await form.written()).toEqual(['laravel', 'rust']);
                await waitFor(() =>
                    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Move rust forward' })),
                );
                await form.audit();
            });

            it('leaves Tab to the browser on a read-only field, which offers to add none', async () => {
                await form.field({ ...tags, readOnly: true, splitKeys: ['Tab'] }, ['rust']);
                const box = await input();
                expect(box.hasAttribute('placeholder')).toBe(false);
                expect(await press(box, 'Tab')).toBe(true);
            });

            it("announces the tag that it removes, in the panel's language", async () => {
                await form.field(tags, ['rust'], { props: { page: inVietnamese } });
                await click(await get('button', sayVietnamese('forms.fields.tags.remove', { label: 'rust' })));
                await waitFor(() =>
                    expect(announced()).toContain(sayVietnamese('controls.removed', { label: 'rust' })),
                );
            });
        });

        describe('of keys and values', () => {
            const pairs = { component: 'KeyValue' };

            it('edits a row per key, adds and deletes rows, and leaves out a row without a key', async () => {
                await form.field(pairs, { venue: 'Hall A' });
                expect((await labelled('Key 1')).value).toBe('venue');
                await type(await labelled('Value 1'), 'Hall B');
                await click(await get('button', 'Add row'));
                await type(await labelled('Value 2'), '2');
                expect(await form.written()).toEqual({ venue: 'Hall B' });
                expect((await labelled('Value 2')).value).toBe('2');
                await type(await labelled('Key 2'), 'floor');
                expect(await form.written()).toEqual({ venue: 'Hall B', floor: '2' });
                await click(await get('button', 'Delete row 1'));
                expect(await form.written()).toEqual({ floor: '2' });
                await form.audit();
            });

            it("keeps a row's inputs as a row before it goes, focuses the row, and puts the other back", async () => {
                await form.field(pairs, { venue: 'Hall A', floor: '2' });
                const floor = await labelled('Value 2');
                await click(await get('button', 'Delete row 1'));
                expect(await labelled('Value 1')).toBe(floor);
                expect(floor.value).toBe('2');
                await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Key 1')));
                await find({ text: 'Deleted venue' });
                await click(await get('button', 'Undo'));
                expect(await form.written()).toEqual({ venue: 'Hall A', floor: '2' });
                await click(await get('button', 'Add row'));
                await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Key 3')));
            });

            it('says on a row that its key is missing, or that another row has it', async () => {
                const doors = [
                    ['door', '2468#'],
                    ['wifi', 'forge-guest'],
                ];
                await form.field({ ...pairs, reorderable: true }, doors);
                const says = async (label: string) => {
                    const input = await labelled(label);
                    return [input.getAttribute('aria-invalid'), described(input)];
                };
                const repeated = 'Another row has the same key. Only the last of them is saved.';
                await type(await labelled('Key 2'), 'door');
                expect(await says('Key 1')).toEqual(['true', repeated]);
                expect(await says('Key 2')).toEqual(['true', repeated]);
                expect(await form.written()).toEqual([['door', 'forge-guest']]);
                await type(await labelled('Key 2'), '');
                expect((await says('Key 1'))[0]).not.toBe('true');
                expect(await says('Key 2')).toEqual(['true', "A row without a key isn't saved."]);
                await click(await get('button', 'Add row'));
                expect((await says('Key 3'))[0], 'a row that nobody filled in').not.toBe('true');
                await form.audit();
            });

            it('keeps the rows as one is added beside a number', async () => {
                await form.field(pairs, { weight: 250 });
                expect((await labelled('Value 1')).value).toBe('250');
                await click(await get('button', 'Add row'));
                await type(await labelled('Key 2'), 'color');
                expect((await labelled('Value 1')).value).toBe('250');
                expect(await form.written()).toEqual({ weight: '250', color: '' });
            });

            it.each([
                [
                    'a list',
                    true,
                    [
                        ['size', { w: 1 }],
                        ['weight', 250],
                    ],
                ],
                ['an object', false, { size: { w: 1 }, weight: 250 }],
            ])('locks the pairs of %s that hold an object, and sends them back', async (_, reorderable, held) => {
                await form.field({ ...pairs, reorderable }, held);
                const value = await labelled('Value 1');
                expect([value.value, value.readOnly]).toEqual(['{"w":1}', true]);
                expect((await labelled('Key 2')).readOnly).toBe(true);
                for (const name of ['Add row', 'Delete row 1', 'Reorder size']) {
                    expect(screen.queryByRole('button', { name })).toBeNull();
                }
                expect(await form.written()).toEqual(held);
            });

            it("keeps the pairs of a list in their order, which a row's handle moves from the keyboard", async () => {
                const doors = [
                    ['door', '2468#'],
                    ['wifi', 'forge-guest'],
                    ['call', 'Linh'],
                ];
                await form.field({ ...pairs, reorderable: true, withoutReorderingButtons: true }, doors);
                const handle = await get('button', 'Reorder call');
                expect(screen.queryByRole('button', { name: 'Move door down' })).toBeNull();
                await carry(handle, 'Home');
                await find({ text: 'Dropped call at position 1 of 3' });
                expect((await labelled('Key 1')).value).toBe('call');
                await type(await labelled('Value 3'), 'forge-staff');
                expect(await form.written()).toEqual([
                    ['call', 'Linh'],
                    ['door', '2468#'],
                    ['wifi', 'forge-staff'],
                ]);
                await form.audit();
            });

            it('names a row without a key by its place, and moves a row with buttons', async () => {
                await form.field({ ...pairs, reorderable: true }, [['door', '2468#']]);
                await click(await get('button', 'Add row'));
                await get('button', 'Reorder Row 2');
                expect((await get('button', 'Move door up')).getAttribute('aria-disabled')).toBe('true');
                await type(await labelled('Key 2'), 'wifi');
                await click(await get('button', 'Move wifi up'));
                expect(await form.written()).toEqual([
                    ['wifi', ''],
                    ['door', '2468#'],
                ]);
            });

            it("moves and deletes a row from the menu that a narrow list folds a row's buttons into", async () => {
                const doors = [
                    ['door', '2468#'],
                    ['wifi', 'forge-guest'],
                ];
                await form.field({ ...pairs, reorderable: true }, doors);
                await click(await get('button', 'Open actions for wifi'));
                expect((await get('menuitem', 'Move down')).getAttribute('aria-disabled')).toBe('true');
                await click(await get('menuitem', 'Move up'));
                expect(await form.written()).toEqual([doors[1], doors[0]]);
                await click(await get('button', 'Open actions for door'));
                await click(await get('menuitem', 'Delete row'));
                expect(await form.written()).toEqual([doors[1]]);
            });

            it('offers no handle on a map, whose keys keep no order, nor on a locked list', async () => {
                await form.field(pairs, { door: '2468#' });
                await labelled('Key 1');
                expect(screen.queryByRole('button', { name: 'Reorder door' })).toBeNull();
                await form.clear();
                await form.field({ ...pairs, reorderable: true, readOnly: true }, [['door', '2468#']]);
                expect((await labelled('Key 1')).value).toBe('door');
                expect(screen.queryByRole('button', { name: 'Reorder door' })).toBeNull();
            });

            it('keeps its stored keys and offers no add or delete button when it is locked', async () => {
                await form.field(
                    { ...pairs, withoutAdding: true, withoutDeleting: true, withoutEditingKeys: true },
                    { venue: 'Hall A' },
                );
                expect((await labelled('Key 1')).readOnly).toBe(true);
                expect(screen.queryByRole('button', { name: 'Add row' })).toBeNull();
                expect(screen.queryByRole('button', { name: 'Delete row 1' })).toBeNull();
                await type(await labelled('Value 1'), 'Hall B');
                expect(await form.written()).toEqual({ venue: 'Hall B' });
            });
        });

        describe('of an icon', () => {
            const icon = { component: 'IconPicker', nullable: true };
            const found = (icons: string[], total = icons.length) => ({
                icons,
                iconNodes: Object.fromEntries(icons.map((name) => [name, [['path', { d: 'M0 0' }]]])),
                total,
            });
            const trigger = () => get<HTMLButtonElement>('button', 'Title');

            it('writes the name of the icon that the user picks, and closes', async () => {
                form.answers(() => found(['anvil', 'bell', 'graduation-cap']));
                await form.field(icon);
                const button = await trigger();
                expect(said(button)).toBe('Pick an icon');
                await click(button);
                const cell = await get('gridcell', 'Graduation cap');
                expect(form.requests[0]).toMatchObject({
                    url: '/admin/posts/fields/title/options?record=1',
                    params: { page: 1 },
                });
                await click(cell);
                expect(said(button)).toBe('Graduation cap');
                await waitFor(() => expect(button.getAttribute('aria-expanded')).toBe('false'));
                expect(await form.written()).toBe('graduation-cap');
                await form.audit();
            });

            it('marks the icon that the field holds, and clears it', async () => {
                form.answers(() => found(['anvil', 'bell']));
                await form.field(icon, 'bell');
                await click(await trigger());
                expect((await get('gridcell', 'Bell')).getAttribute('aria-selected')).toBe('true');
                await click(screen.getByRole('button', { name: 'Clear the icon', hidden: true }));
                await press(await get('searchbox', 'Search icons…'), 'Escape');
                expect(await form.written()).toBeNull();
            });

            it('searches as the user types, and the down arrow goes to the first icon found', async () => {
                form.answers(({ params }) => {
                    if (params?.search === 'ca') return found(['cat', 'cable-car']);
                    return found(params?.search ? [] : ['anvil', 'bell']);
                });
                await form.field(icon);
                await click(await trigger());
                await get('gridcell', 'Anvil');
                const search = await get('searchbox', 'Search icons…');
                await type(search, 'ca');
                const cat = await get('gridcell', 'Cat');
                expect(form.requests.at(-1)).toMatchObject({ params: { search: 'ca', page: 1 } });
                expect(screen.queryByRole('gridcell', { name: 'Anvil' })).toBeNull();
                await press(search, 'ArrowDown');
                expect(document.activeElement).toBe(cat);
                await type(search, 'zzz');
                await find({ text: 'No icons found' });
            });

            it('loads the next page as its last rows show', async () => {
                form.answers(({ params }) => found(params?.page === 2 ? ['cat'] : ['anvil', 'bell'], 3));
                await form.field(icon);
                await click(await trigger());
                await get('gridcell', 'Cat');
                expect(screen.getAllByRole('gridcell')).toHaveLength(3);
                expect(form.requests.map(({ params }) => params?.page)).toEqual([1, 2]);
            });

            it('says that the icons failed to load, and opens nothing while it is disabled', async () => {
                form.answers(() => Promise.reject(new Error('offline')));
                await form.field(icon);
                await click(await trigger());
                await find({ text: "Couldn't load the icons. Try again." });
                await form.clear();
                await form.field({ ...icon, disabled: true }, 'bell');
                expect((await trigger()).disabled).toBe(true);
                expect(screen.queryByRole('button', { name: 'Clear the icon' })).toBeNull();
            });
        });
    });
}
