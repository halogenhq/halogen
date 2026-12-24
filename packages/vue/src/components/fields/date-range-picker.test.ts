// @vitest-environment jsdom
import type { FormDataConvertible } from '@inertiajs/core';
import { fireEvent, screen } from '@testing-library/vue';
import { act, cleanup, draw } from '@/test/draw';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h, shallowRef } from 'vue';
import DateRangePickerField from '@/components/fields/date-range-picker.vue';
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
        const from = shallowRef<FormDataConvertible>(start);
        const to = shallowRef<FormDataConvertible>(end);
        const props = (value: typeof from, write: (value: FormDataConvertible) => void, name: string) => ({
            value: value.value,
            change: (next: FormDataConvertible) => {
                write(next);
                value.value = next;
            },
            id: name,
            disabled: false,
        });
        draw(() =>
            h(DateRangePickerField, {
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
                change: () => {},
                id,
                disabled,
            });
            draw(() =>
                h(DateRangePickerField, {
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
        await fireEvent.update(end, '');
        await fireEvent.keyDown(end, { key: 'Enter' });
        expect(writes.start).toHaveBeenLastCalledWith(null);
        expect(writes.end).toHaveBeenLastCalledWith(null);
    });
});

describe('a date range', () => {
    const starts = { ...picker, name: 'starts_at', label: 'Starts at', timezone: 'Asia/Ho_Chi_Minh' };
    const ends = { ...starts, name: 'ends_at', label: 'Ends at' };

    // Holds each end's value in state.
    const Range = defineComponent(
        (props: { errors?: { start?: string; end?: string }; hiddenLabel?: boolean }) => {
            const { errors = {}, hiddenLabel } = props;
            const from = shallowRef<FormDataConvertible>(null);
            const to = shallowRef<FormDataConvertible>(null);
            return () =>
                h(DateRangePickerField, {
                    component: { label: 'When', hiddenLabel, children: [] } as never,
                    start: {
                        component: starts,
                        value: from.value,
                        change: (next: FormDataConvertible) => (from.value = next),
                        id: 'starts_at',
                        disabled: false,
                        error: errors.start,
                    },
                    end: {
                        component: ends,
                        value: to.value,
                        change: (next: FormDataConvertible) => (to.value = next),
                        id: 'ends_at',
                        disabled: false,
                        error: errors.end,
                    },
                });
        },
        { props: ['errors', 'hiddenLabel'] },
    );

    it('reads a hidden label out alone', () => {
        draw(() => h(Range, { hiddenLabel: true }));
        expect(screen.getByRole('group', { name: 'When' })).toBeTruthy();
        expect(screen.getByText('When').className).toContain('sr-only');
    });

    it('says that the other end is empty once one end alone holds a date (UX-011)', async () => {
        draw(() => h(Range));
        const start = screen.getByLabelText('Starts at');
        const end = screen.getByLabelText('Ends at');
        await fireEvent.update(start, '12/01/2026');
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
        await fireEvent.blur(start);
        expect(screen.getByText('Enter both dates: Ends at is empty').id).toBe('ends_at-error');
        expect(end.getAttribute('aria-invalid')).toBe('true');
        expect(end.getAttribute('aria-describedby')).toContain('ends_at-error');
        expect(start.getAttribute('aria-invalid')).not.toBe('true');

        await fireEvent.update(end, '12/05/2026');
        await fireEvent.keyDown(end, { key: 'Enter' });
        await fireEvent.blur(end);
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
    });

    it("says so when the date alone is committed with Enter, and a server's error comes first", async () => {
        draw(() => h(Range, { errors: { end: 'The end is required.' } }));
        const start = screen.getByLabelText('Starts at');
        await fireEvent.update(start, '12/01/2026');
        await act(async () => {
            await fireEvent.keyDown(start, { key: 'Enter' });
        });
        expect(screen.getByText('The end is required.')).toBeTruthy();
        expect(screen.queryByText(/Enter both dates/)).toBeNull();
    });

    it("says the zone's offset once, after its last end, for both ends", () => {
        draw(() => h(Range, { errors: { start: 'Pick a start.', end: 'Pick an end.' } }));
        const offset = screen.getByText('GMT+7');
        expect(screen.getByText('Pick an end.').closest('[data-invalid=true]')).not.toBeNull();
        expect(offset.closest('[data-halogen-field="DateTimePicker"]')?.textContent).toContain('Ends at');
        for (const name of ['Starts at', 'Ends at'])
            expect(screen.getByRole('textbox', { name }).getAttribute('aria-describedby')).toContain(offset.id);
    });
});
