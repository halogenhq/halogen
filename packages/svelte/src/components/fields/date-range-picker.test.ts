// @vitest-environment jsdom
import type { FormDataConvertible } from '@inertiajs/core';
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { component, part } from '@/test/parts';
import { box } from '@/test/draw.svelte';
import DateRangePickerField from '@/components/fields/date-range-picker.svelte';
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
        const from = box<FormDataConvertible>(start);
        const to = box<FormDataConvertible>(end);
        const props = (value: typeof from, write: (value: FormDataConvertible) => void, name: string) => ({
            value: value.current,
            onChange: (next: FormDataConvertible) => {
                write(next);
                value.current = next;
            },
            id: name,
            disabled: false,
        });
        draw(() =>
            part(DateRangePickerField, {
                component,
                start: { component: starts, ...props(from, writes.start, 'starts_at') },
                end: { component: ends, ...props(to, writes.end, 'ends_at') },
            }),
        );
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
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Ends at' }));
        expect(await screen.findByRole('grid', { name: 'March 2027' })).toBeTruthy();
    });
});

describe('a date range', () => {
    const starts = { ...picker, name: 'starts_at', label: 'Starts at', timezone: 'Asia/Ho_Chi_Minh' };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at' };

    // Holds each end's value in state.
    const Range = component((props: { errors?: { start?: string; end?: string }; hiddenLabel?: boolean }) => {
        const { errors = {}, hiddenLabel } = props;
        const from = box<FormDataConvertible>(null);
        const to = box<FormDataConvertible>(null);
        return () =>
            part(DateRangePickerField, {
                component: { label: 'When', hiddenLabel, children: [] } as never,
                start: {
                    component: starts,
                    value: from.current,
                    onChange: (next: FormDataConvertible) => (from.current = next),
                    id: 'starts_at',
                    disabled: false,
                    error: errors.start,
                },
                end: {
                    component: ends,
                    value: to.current,
                    onChange: (next: FormDataConvertible) => (to.current = next),
                    id: 'ends_at',
                    disabled: false,
                    error: errors.end,
                },
            });
    });

    it("says so when the date alone is committed with Enter, and a server's error comes first", async () => {
        draw(() => part(Range, { errors: { end: 'The end is required.' } }));
        const start = screen.getByLabelText('Starts at');
        await fireEvent.input(start, '12/01/2026');
        await act(async () => {
            await fireEvent.keyDown(start, { key: 'Enter' });
        });
        expect(screen.getByText('The end is required.')).toBeTruthy();
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
    });
});
