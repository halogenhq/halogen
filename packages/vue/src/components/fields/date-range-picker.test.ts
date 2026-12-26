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
});
