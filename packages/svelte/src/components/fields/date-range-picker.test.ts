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

    it('labels the range and an input for each end, and picks both ends in one calendar', async () => {
        const writes = rangeOf(null, null, { ...range, helperText: 'Venues book by the quarter hour.' } as never);
        expect(screen.getByRole('group', { name: 'When' })).toBeTruthy();
        expect(screen.getByLabelText('Starts at').getAttribute('aria-describedby')).toContain('starts_at-range');
        expect(screen.getByLabelText('Ends at')).toBeTruthy();
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Starts at' }));
        await screen.findByRole('grid', { name: 'March 2027' });
        await fireEvent.click(screen.getByRole('gridcell', { name: /March 2, 2027/ }));
        await fireEvent.click(screen.getByRole('gridcell', { name: /March 4, 2027/ }));
        const [start] = writes.start.mock.lastCall!;
        const [end] = writes.end.mock.lastCall!;
        expect(start).toBe('2027-03-02T00:00:00.000Z');
        expect(end).toBe('2027-03-04T00:00:00.000Z');
    });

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

    it("writes each end's time from its own list of steps", async () => {
        const writes = rangeOf('2027-03-04T11:00:00Z', '2027-03-04T14:00:00Z');
        expect(screen.getByLabelText('Starts at')).toHaveProperty('value', expect.stringMatching(/2027|3\/4/));
        await fireEvent.click(screen.getByRole('combobox', { name: 'Time of Ends at' }));
        await fireEvent.click(await screen.findByRole('option', { name: /^03:45\sPM$/ }));
        expect(writes.end).toHaveBeenLastCalledWith('2027-03-04T15:45:00.000Z');
        expect(writes.start).not.toHaveBeenCalled();
    });

    it("marks each end's date as read-only or disabled, which the field says for its label", () => {
        const both = (readOnly: boolean, disabled: boolean) => {
            const props = (component: typeof starts | typeof ends, id: string) => ({
                component: { ...component, readOnly },
                value: null,
                onChange: () => {},
                id,
                disabled,
            });
            draw(() =>
                part(DateRangePickerField, {
                    component: range,
                    start: props(starts, 'starts_at'),
                    end: props(ends, 'bothat'),
                }),
            );
            const inputs = ['Starts at', 'Ends at'].map((label) => {
                const input = screen.getByLabelText<HTMLInputElement>(label);
                return [input.readOnly, input.disabled];
            });
            cleanup();
            return inputs;
        };
        expect(both(false, false)).toEqual([
            [false, false],
            [false, false],
        ]);
        expect(both(true, false)).toEqual([
            [true, false],
            [true, false],
        ]);
        expect(both(false, true).map(([, disabled]) => disabled)).toEqual([true, true]);
    });

    it('clears both ends when either date is cleared', async () => {
        const writes = rangeOf('2027-03-04T11:00:00Z', '2027-03-04T14:00:00Z');
        const end = screen.getByLabelText('Ends at');
        await fireEvent.input(end, '');
        await fireEvent.keyDown(end, { key: 'Enter' });
        expect(writes.start).toHaveBeenLastCalledWith(null);
        expect(writes.end).toHaveBeenLastCalledWith(null);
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

    it('reads a hidden label out alone', () => {
        draw(() => part(Range, { hiddenLabel: true }));
        expect(screen.getByRole('group', { name: 'When' })).toBeTruthy();
        expect(screen.getByText('When').className).toContain('sr-only');
    });

    it('says that the other end is empty once one end alone holds a date (UX-011)', async () => {
        draw(() => part(Range));
        const start = screen.getByLabelText('Starts at');
        const end = screen.getByLabelText('Ends at');
        await fireEvent.input(start, '12/01/2026');
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
        await fireEvent.blur(start);
        expect(screen.getByText('Enter both dates: Ends at is empty').id).toBe('ends_at-error');
        expect(end.getAttribute('aria-invalid')).toBe('true');
        expect(end.getAttribute('aria-describedby')).toContain('ends_at-error');
        expect(start.getAttribute('aria-invalid')).not.toBe('true');

        await fireEvent.input(end, '12/05/2026');
        await fireEvent.keyDown(end, { key: 'Enter' });
        await fireEvent.blur(end);
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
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

    it("says the zone's offset once, after its last end, for both ends", () => {
        draw(() => part(Range, { errors: { start: 'Pick a start.', end: 'Pick an end.' } }));
        const offset = screen.getByText('GMT+7');
        expect(screen.getByText('Pick an end.').closest('[data-invalid=true]')).not.toBeNull();
        expect(offset.closest('[data-halogen-field="DateTimePicker"]')?.textContent).toContain('Ends at');
        for (const name of ['Starts at', 'Ends at'])
            expect(screen.getByRole('textbox', { name }).getAttribute('aria-describedby')).toContain(offset.id);
    });
});
