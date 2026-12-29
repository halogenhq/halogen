// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { DateTimePickerField as BareDateTimePickerField } from '@/components/fields/date-time-picker';
import { controlled, native, framed } from '@/test/fields';

const DateTimePickerField = framed(BareDateTimePickerField);

afterEach(cleanup);

describe('DateTimePickerField', () => {
    // Seconds other than `00`, which the input's value would leave out.
    const local = '2026-12-02T10:30:15';

    it('shows a value written elsewhere', () => {
        const { set } = controlled(new Date(local).toISOString(), (props) => (
            <DateTimePickerField component={native} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', local);
        set(new Date('2027-01-05T08:00:30').toISOString());
        expect(input).toHaveProperty('value', '2027-01-05T08:00:30');
    });
});

const startPicker: FieldBase & { inputWidth: string } = {
    name: 'starts_at',
    label: 'Starts at',
    required: false,
    inputWidth: '10rem',
};

function DatePicker({ component, error }: { component: typeof startPicker; error?: string }) {
    const [value, setValue] = useState<FormDataConvertible>(null);
    return (
        <DateTimePickerField
            component={component}
            value={value}
            onChange={setValue}
            id="starts_at"
            disabled={false}
            error={error}
        />
    );
}

describe("the date and time inputs' rings (UX-029)", () => {
    it('mark the date and each segment of the time invalid', () => {
        render(<DatePicker component={startPicker} error="Pick a start." />);
        const date = screen.getByLabelText('Starts at');
        const time = screen.getByRole('group', { name: 'Time of Starts at' });
        expect(date.getAttribute('data-slot')).toBe('input-group-control');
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
        render(
            <>
                <DatePicker
                    component={{ ...startPicker, withoutTimezone: true, minutesStep: 30 } as typeof startPicker}
                />
                <DateTimePickerField
                    component={
                        {
                            ...startPicker,
                            name: 'ends_at',
                            label: 'Ends at',
                            withoutTimezone: true,
                        } as typeof startPicker
                    }
                    value="2026-12-02T18:00:00"
                    onChange={() => {}}
                    id="ends_at"
                    disabled={false}
                />
            </>,
        );
        const segments = screen.getByRole('group', { name: 'Time of Ends at' });
        expect(within(segments).getByRole('spinbutton', { name: /AM\/PM/i })).toBeTruthy();
        fireEvent.click(screen.getByRole('combobox', { name: 'Time of Starts at' }));
        expect((await screen.findByRole('option', { name: /^06:00\sPM$/ })).textContent).toMatch(/PM$/);
    });
});
