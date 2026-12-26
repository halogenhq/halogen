// @vitest-environment jsdom
import type { FormDataConvertible } from '@inertiajs/core';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { DateRangePickerField } from '@/components/fields/date-range-picker';
import { picker } from '@/test/fields';

beforeEach(() => vi.useFakeTimers({ toFake: ['Date'], now: Date.parse('2027-03-01T12:00:00Z') }));

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('DateRangePickerField', () => {
    const range = { label: 'When', children: [] };
    const starts = {
        ...picker,
        name: 'starts_at',
        label: 'Starts at',
        timezone: 'UTC',
        minutesStep: 15,
    };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at' };

    // Records what each end writes.
    function rangeOf(start: string | null, end: string | null, component = range) {
        const writes = { start: vi.fn(), end: vi.fn() };
        function Store() {
            const [from, setFrom] = useState<FormDataConvertible>(start);
            const [to, setTo] = useState<FormDataConvertible>(end);
            const props = (
                value: FormDataConvertible,
                set: (value: FormDataConvertible) => void,
                write: (value: FormDataConvertible) => void,
                name: string,
            ) => ({
                value,
                onChange: (next: FormDataConvertible) => {
                    write(next);
                    set(next);
                },
                id: name,
                disabled: false,
            });
            return (
                <DateRangePickerField
                    component={component}
                    start={{ component: starts, ...props(from, setFrom, writes.start, 'starts_at') }}
                    end={{ component: ends, ...props(to, setTo, writes.end, 'ends_at') }}
                />
            );
        }
        render(<Store />);
        return writes;
    }

    it("opens the calendar from either end, whose input is the schema's width at most (B14)", async () => {
        rangeOf(null, null);
        for (const label of ['Starts at', 'Ends at']) {
            const box = screen.getByLabelText(label).parentElement!;
            expect(box.className).toContain('max-w-(--input-width)');
            expect(box.style.getPropertyValue('--input-width')).toBe('10rem');
            expect(box.className).not.toMatch(/(^|\s)sm:w-/);
        }
        fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Ends at' }));
        expect(await screen.findByRole('grid', { name: 'March 2027' })).toBeTruthy();
    });
});

describe('a date range', () => {
    const starts = { ...picker, name: 'starts_at', label: 'Starts at', timezone: 'Asia/Ho_Chi_Minh' };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at' };

    // Holds each end's value in state.
    function Range({ errors = {}, hiddenLabel }: { errors?: { start?: string; end?: string }; hiddenLabel?: boolean }) {
        const [from, setFrom] = useState<FormDataConvertible>(null);
        const [to, setTo] = useState<FormDataConvertible>(null);
        return (
            <DateRangePickerField
                component={{ label: 'When', hiddenLabel, children: [] } as never}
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
});
