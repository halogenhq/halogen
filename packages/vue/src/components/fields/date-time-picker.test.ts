// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { fireEvent, screen, within } from '@testing-library/vue';
import { cleanup, draw, showPage } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { Fragment, h } from 'vue';
import { DateTimePickerField as BareDateTimePickerField } from '@/components/fields/date-time-picker';
import { base, classes, controlled, field, native, framed } from '@/test/fields';

const DateTimePickerField = framed(BareDateTimePickerField);

// The zone that `Date` reads the tests' local times in.
beforeEach(() => showPage('/admin', { panel: { timezone: Intl.DateTimeFormat().resolvedOptions().timeZone } }));
afterEach(cleanup);

describe('DateTimePickerField', () => {
    // Seconds other than `00`, which the input's value would leave out.
    const local = '2026-12-02T10:30:15';

    it('shows a value written elsewhere', async () => {
        const { set } = controlled(new Date(local).toISOString(), (props) =>
            h(DateTimePickerField, { component: native, ...props }),
        );
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', local);
        await set(new Date('2027-01-05T08:00:30').toISOString());
        expect(input).toHaveProperty('value', '2027-01-05T08:00:30');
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
