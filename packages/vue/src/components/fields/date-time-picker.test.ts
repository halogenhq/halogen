// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { fireEvent, screen, within } from '@testing-library/vue';
import { act, cleanup, draw, showPage } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { Fragment, h } from 'vue';
import { DateTimePickerField as BareDateTimePickerField } from '@/components/fields/date-time-picker';
import { base, classes, controlled, field, native, picker, framed } from '@/test/fields';

const DateTimePickerField = framed(BareDateTimePickerField);

// The zone that `Date` reads the tests' local times in.
beforeEach(() => showPage('/admin', { panel: { timezone: Intl.DateTimeFormat().resolvedOptions().timeZone } }));
afterEach(cleanup);

describe('DateTimePickerField', () => {
    // Seconds other than `00`, which the input's value would leave out.
    const local = '2026-12-02T10:30:15';

    it('shows an instant in local time and writes it in UTC, or null when empty', async () => {
        const { onChange } = controlled(null, (props) => h(DateTimePickerField, { component: native, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '');
        expect(input.classList).toContain('max-w-96');
        await fireEvent.update(input, local);
        expect(onChange).toHaveBeenLastCalledWith(new Date(local).toISOString());
        expect(input).toHaveProperty('value', local);
        await fireEvent.update(input, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('disables the date, each part of the time and the field around them', () => {
        controlled(null, (props) => h(DateTimePickerField, { component: picker, ...props }), { disabled: true });
        const date = screen.getByLabelText('Title');
        expect(date).toHaveProperty('disabled', true);
        expect(date.closest('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(true);
        const time = within(screen.getByRole('group', { name: 'Time of Title' })).getAllByRole('spinbutton');
        expect(time.map((segment) => (segment as HTMLInputElement).disabled)).toEqual(time.map(() => true));
    });

    it('shows the format of a date, and goes to a birthday by its month and year', async () => {
        const component = { ...picker, withoutTime: true, minDate: '1926-01-01', maxDate: '2026-12-31' };
        const { onChange } = controlled(null, (props) => h(DateTimePickerField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('placeholder')).toBe('MM/DD/YYYY');
        expect(document.getElementById(input.getAttribute('aria-describedby')!)!.textContent).toBe('MM/DD/YYYY');
        await fireEvent.click(screen.getByRole('button', { name: /^Choose a date/ }));
        const year = await screen.findByRole('combobox', { name: 'Year' });
        expect(within(year).getAllByRole('option')).toHaveLength(101);
        await fireEvent.update(year, '1988');
        await fireEvent.update(screen.getByRole('combobox', { name: 'Month' }), '4');
        await fireEvent.click(await screen.findByRole('gridcell', { name: /April 12, 1988/ }));
        expect(onChange).toHaveBeenLastCalledWith('1988-04-12');
    });

    it('shows a value written elsewhere', async () => {
        const { set } = controlled(new Date(local).toISOString(), (props) =>
            h(DateTimePickerField, { component: native, ...props }),
        );
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', local);
        await set(new Date('2027-01-05T08:00:30').toISOString());
        expect(input).toHaveProperty('value', '2027-01-05T08:00:30');
    });

    it('writes a date without a time as it is, or null when empty, within its bounds', async () => {
        const component = { ...native, withoutTime: true, minDate: '2026-01-01', maxDate: '2026-12-31' };
        const { onChange } = controlled('2026-12-02', (props) => h(DateTimePickerField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input.getAttribute('type')).toBe('date');
        // As wide as a typed date, the schema's `inputWidth`, rather than its column.
        expect(input.className).toContain('max-w-(--input-width)');
        // Its text is 16 px there, and 14 elsewhere.
        expect(input.className).toContain('pointer-coarse:max-w-[calc(var(--input-width)*16/14)]');
        expect(input.parentElement!.style.getPropertyValue('--input-width')).toBe('10rem');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual(['2026-01-01', '2026-12-31']);
        expect(input).toHaveProperty('value', '2026-12-02');
        await fireEvent.update(input, '2026-12-04');
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04');
        await fireEvent.update(input, '');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it("shows an instant in the field's time zone, without seconds when it asks", async () => {
        const component = { ...native, timezone: 'Asia/Ho_Chi_Minh', withoutSeconds: true };
        const { onChange } = controlled('2026-12-02T03:30:15Z', (props) =>
            h(DateTimePickerField, { component, ...props }),
        );
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2026-12-02T10:30');
        expect(input.getAttribute('step')).toBe('60');
        expect(screen.getByText('GMT+7')).toBeTruthy();
        expect(screen.getByText('Asia/Ho_Chi_Minh').getAttribute('role')).toBe('tooltip');
        await fireEvent.update(input, '2026-12-02T11:00');
        expect(onChange).toHaveBeenLastCalledWith('2026-12-02T04:00:00.000Z');
    });

    it("writes a wall time at the zone's offset on its date, across daylight saving", async () => {
        const component = { ...native, timezone: 'America/New_York' };
        const { onChange } = controlled(null, (props) => h(DateTimePickerField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        await fireEvent.update(input, '2026-03-08T03:30:00');
        expect(onChange).toHaveBeenLastCalledWith('2026-03-08T07:30:00.000Z');
        await fireEvent.update(input, '2026-11-01T12:00:00');
        expect(onChange).toHaveBeenLastCalledWith('2026-11-01T17:00:00.000Z');
    });

    it('bounds an instant by the start and the end of its dates in the zone it shows', () => {
        const component = { ...native, timezone: 'Asia/Ho_Chi_Minh', minDate: '2026-01-01', maxDate: '2026-12-31' };
        controlled(null, (props) => h(DateTimePickerField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual([
            '2026-01-01T00:00:00',
            '2026-12-31T23:59:59',
        ]);
    });

    it('writes a wall time as it is, without a time zone, within the bounds of its own dates', async () => {
        const component = { ...native, withoutTimezone: true, minDate: '2026-01-01', maxDate: '2026-12-31' };
        const { onChange } = controlled('2026-12-02T10:30:15', (props) =>
            h(DateTimePickerField, { component, ...props }),
        );
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2026-12-02T10:30:15');
        expect([input.getAttribute('min'), input.getAttribute('max')]).toEqual([
            '2026-01-01T00:00:00',
            '2026-12-31T23:59:59',
        ]);
        expect(screen.queryByText(/GMT/)).toBeNull();
        await fireEvent.update(input, '2026-12-04T18:30');
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04T18:30');
    });
});

describe('DateTimePickerField, designed', () => {
    // Commits the date with Enter.
    async function typeDate(text: string) {
        const input = screen.getByLabelText('Title');
        await fireEvent.update(input, text);
        await fireEvent.keyDown(input, { key: 'Enter' });
    }

    it("writes a typed date at midnight in the field's zone until a time is picked, beside the zone's offset", async () => {
        const component = { ...picker, timezone: 'Asia/Ho_Chi_Minh' };
        const { onChange } = controlled(null, (props) => h(DateTimePickerField, { component, ...props }));
        await typeDate('2026-12-02');
        expect(onChange).toHaveBeenLastCalledWith('2026-12-01T17:00:00.000Z');
        expect(screen.getByRole('group', { name: 'Time of Title' })).toBeTruthy();
        expect(screen.getByText('GMT+7')).toBeTruthy();
        expect(screen.getByText('Asia/Ho_Chi_Minh').getAttribute('role')).toBe('tooltip');
        expect(screen.getByLabelText('Title').getAttribute('aria-describedby')).toContain('title-time-zone');
    });

    it('picks a date in the calendar, which opens on the stored month and offers no disabled date', async () => {
        const component = { ...picker, withoutTime: true, disabledDates: ['2026-12-25'], firstDayOfWeek: 1 };
        const { onChange } = controlled('2026-12-02', (props) => h(DateTimePickerField, { component, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Title' }));
        const grid = await screen.findByRole('grid', { name: 'December 2026' });
        // The month's name and choices sit outside the grid, whose children are rows alone.
        expect(grid.querySelector('select, [role="heading"], h2, caption')).toBeNull();
        expect(screen.getByRole('combobox', { name: 'Month' })).toBeTruthy();
        expect(grid.querySelector('[role="columnheader"]')?.getAttribute('aria-label') ?? grid.textContent).toMatch(
            /^Mo/,
        );
        expect(screen.getByRole('gridcell', { name: /December 25, 2026/ }).getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(screen.getByRole('gridcell', { name: /December 4, 2026/ }));
        expect(onChange).toHaveBeenLastCalledWith('2026-12-04');
    });

    it("lists the times that its minutes step allows on the locale's clock and writes the one picked, as a wall time", async () => {
        const component = { ...picker, withoutTimezone: true, withoutSeconds: true, minutesStep: 15 };
        const { onChange } = controlled('2026-12-02T10:30:00', (props) =>
            h(DateTimePickerField, { component, ...props }),
        );
        const time = screen.getByRole('combobox', { name: 'Time of Title' });
        expect(time.textContent).toMatch(/^10:30\sAM$/);
        await fireEvent.click(time);
        const times = await screen.findAllByRole('option');
        expect(times).toHaveLength(96);
        expect(times.slice(0, 3).map((option) => option.textContent?.replace(/\s/g, ' '))).toEqual([
            '12:00 AM',
            '12:15 AM',
            '12:30 AM',
        ]);
        await fireEvent.click(screen.getByRole('option', { name: /^06:45\sPM$/ }));
        expect(onChange).toHaveBeenLastCalledWith('2026-12-02T18:45:00');
        await act(async () => {
            await checkPattern(time.closest('[data-slot="field"]')!, 'combobox');
        });
    });

    it('clears to null', async () => {
        const component = { ...picker, withoutTime: true };
        const { onChange } = controlled('2026-12-02', (props) => h(DateTimePickerField, { component, ...props }));
        await typeDate('');
        expect(onChange).toHaveBeenLastCalledWith(null);
    });
});

const startPicker: FieldBase & { inputWidth: string } = {
    name: 'starts_at',
    label: 'Starts at',
    required: false,
    inputWidth: '10rem',
};

const pick = (component: typeof startPicker, error?: string) =>
    controlled(null, (props) => h(DateTimePickerField, { component, ...props }), { id: 'starts_at', error });

describe("the date and time inputs' rings (UX-029)", () => {
    it("draw the registry's focus halo and an invalid ring around the date and the time", () => {
        pick(startPicker, 'Pick a start.');
        const date = screen.getByLabelText('Starts at');
        const time = screen.getByRole('group', { name: 'Time of Starts at' });
        const group = date.closest('[data-slot="input-group"]')!;
        expect(date.getAttribute('data-slot')).toBe('input-group-control');
        expect(group.className).toMatch(/has-\[\[data-slot=input-group-control\]:focus-visible\]:\S*:ring-3/);
        expect(group.className).toMatch(/has-\[\[data-slot\]\[aria-invalid=true\]\]:\S*:ring-3/);
        // A time's segments take the focus in turn, so each is the control whose rings the group draws.
        for (const segment of within(time).getAllByRole('spinbutton')) {
            expect(segment.dataset.slot).toBe('input-group-control');
            expect(segment.getAttribute('aria-invalid')).toBe('true');
        }
        for (const control of [date, time]) expect(control.getAttribute('aria-invalid')).toBe('true');
    });
});

describe("a stepped time's clock (UX-017)", () => {
    it('lists the times on the clock that the time segments show', async () => {
        draw(() =>
            h(Fragment, [
                h(DateTimePickerField, {
                    component: { ...startPicker, withoutTimezone: true, minutesStep: 30 } as typeof startPicker,
                    value: null,
                    id: 'starts_at',
                    disabled: false,
                }),
                h(DateTimePickerField, {
                    component: {
                        ...startPicker,
                        name: 'ends_at',
                        label: 'Ends at',
                        withoutTimezone: true,
                    } as typeof startPicker,
                    value: '2026-12-02T18:00:00',
                    id: 'ends_at',
                    disabled: false,
                }),
            ]),
        );
        const segments = screen.getByRole('group', { name: 'Time of Ends at' });
        expect(within(segments).getByRole('spinbutton', { name: /AM\/PM/i })).toBeTruthy();
        await fireEvent.click(screen.getByRole('combobox', { name: 'Time of Starts at' }));
        expect((await screen.findByRole('option', { name: /^06:00\sPM$/ })).textContent).toMatch(/PM$/);
    });
});

describe("a field's control takes the density's height", () => {
    it("as a date's input and a time's segments, whose day period grows to its text", () => {
        field(null, (props) => h(DateTimePickerField, { component: { ...base, inputWidth: '10rem' }, ...props }));
        expect(classes(screen.getByLabelText('Title').closest('[data-slot="input-group"]'))).toContain('h-8');
        const time = screen.getByRole('group', { name: 'Time of Title' });
        expect(classes(time)).toContain('h-8');
        expect(time.className).not.toMatch(/(^|\s)\S*:w-\S+/);
    });
});
