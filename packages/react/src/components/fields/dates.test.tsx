// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { DateRangePickerField } from '@/components/fields/date-range-picker';
import { DateTimePickerField } from '@/components/fields/date-time-picker';

afterEach(cleanup);

// The design tokens, which the tests read beside the package, as its own stylesheet does.
const tokens = readFileSync(join(process.cwd(), '../core/css/tokens.css'), 'utf8');

const picker: FieldBase & { inputWidth: string } = {
    name: 'starts_at',
    label: 'Starts at',
    required: false,
    inputWidth: '10rem',
};

/** Renders a date and time picker over a value in React state. */
function DatePicker({ component, error }: { component: typeof picker; error?: string }) {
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

describe("the calendar's month (UX-002)", () => {
    it('sizes its cells from a control height that the tokens define', async () => {
        render(<DatePicker component={{ ...picker, withoutTime: true } as typeof picker} />);
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Starts at' }));
        const grid = await screen.findByRole('grid');
        const calendar = grid.closest<HTMLElement>('[data-slot="calendar"]')!;
        const [, token] = /^var\((--[\w-]+)\)$/.exec(calendar.style.getPropertyValue('--cell-size')) ?? [];
        expect(token).toBeTruthy();
        expect(tokens).toMatch(new RegExp(`${token}:`));
    });
});

describe("the date and time inputs' rings (UX-029)", () => {
    it("draw the registry's focus halo and an invalid ring on the date and on the time", () => {
        render(<DatePicker component={picker} error="Pick a start." />);
        const date = screen.getByLabelText('Starts at');
        const time = screen.getByRole('group', { name: 'Time of Starts at' });
        for (const control of [date, time]) {
            expect(control.className).not.toMatch(/(^|\s)(focus-visible|focus-within):ring-1(\s|$)/);
            expect(control.className).toMatch(/aria-invalid:ring-3/);
            expect(control.getAttribute('aria-invalid')).toBe('true');
        }
        expect(date.className).toMatch(/focus-visible:ring-3 focus-visible:ring-ring\/50/);
        expect(time.className).toMatch(/focus-within:ring-3 focus-within:ring-ring\/50/);
    });
});

describe("a stepped time's clock (UX-017)", () => {
    it('lists the times on the clock that the time segments show', async () => {
        render(
            <>
                <DatePicker component={{ ...picker, withoutTimezone: true, minutesStep: 30 } as typeof picker} />
                <DateTimePickerField
                    component={{ ...picker, name: 'ends_at', label: 'Ends at', withoutTimezone: true } as typeof picker}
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

describe('a date range', () => {
    const starts = { ...picker, timezone: 'Asia/Ho_Chi_Minh' };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at' };

    /** Renders a range over a value for each end in React state, and records what each end writes. */
    function Range({ errors = {} }: { errors?: { start?: string; end?: string } }) {
        const [from, setFrom] = useState<FormDataConvertible>(null);
        const [to, setTo] = useState<FormDataConvertible>(null);
        return (
            <DateRangePickerField
                component={{ label: 'When', children: [] } as never}
                start={{
                    component: starts,
                    value: from,
                    onChange: setFrom,
                    id: 'starts_at',
                    disabled: false,
                    error: errors.start,
                }}
                end={{ component: ends, value: to, onChange: setTo, id: 'ends_at', disabled: false, error: errors.end }}
            />
        );
    }

    it('says that the other end is empty once one end alone holds a date (UX-011)', () => {
        render(<Range />);
        const start = screen.getByLabelText('Starts at');
        const end = screen.getByLabelText('Ends at');
        fireEvent.change(start, { target: { value: '12/01/2026' } });
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
        fireEvent.blur(start);
        expect(screen.getByText('Enter both dates: Ends at is empty.').id).toBe('ends_at-error');
        expect(end.getAttribute('aria-invalid')).toBe('true');
        expect(end.getAttribute('aria-describedby')).toContain('ends_at-error');
        expect(start.getAttribute('aria-invalid')).not.toBe('true');

        fireEvent.change(end, { target: { value: '12/05/2026' } });
        fireEvent.keyDown(end, { key: 'Enter' });
        fireEvent.blur(end);
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
    });

    it("says so when the date alone is committed with Enter, and a server's error comes first", () => {
        render(<Range errors={{ end: 'The end is required.' }} />);
        const start = screen.getByLabelText('Starts at');
        fireEvent.change(start, { target: { value: '12/01/2026' } });
        act(() => {
            fireEvent.keyDown(start, { key: 'Enter' });
        });
        expect(screen.getByText('The end is required.')).toBeTruthy();
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
    });

    it("keeps the zone's offset on the row of the end's controls, above its error (UX-069)", () => {
        render(<Range errors={{ start: 'Pick a start.', end: 'Pick an end.' }} />);
        const offset = screen.getByText('GMT+7');
        const row = screen.getByRole('group', { name: 'Time of Ends at' }).parentElement!;
        expect(offset.parentElement).toBe(row);
        expect(row.contains(screen.getByText('Pick an end.'))).toBe(false);
    });
});
