// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import DateRangePickerField from '@/components/fields/date-range-picker.svelte';
import { picker } from '@/test/fields';

beforeEach(() => vi.useFakeTimers({ toFake: ['Date'], now: Date.parse('2027-03-01T12:00:00Z') }));

afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('DateRangePickerField', () => {
    const starts = {
        ...picker,
        name: 'starts_at',
        label: 'Starts at',
        timezone: 'UTC',
        minutesStep: 15,
    };

    it("opens the calendar from either end, whose input is the schema's width at most (B14)", async () => {
        const end = (component: typeof starts) => ({
            component,
            value: null,
            onChange: () => {},
            id: component.name,
            disabled: false,
        });
        draw(() =>
            part(DateRangePickerField, {
                component: { label: 'When', children: [] },
                start: end(starts),
                end: end({ ...starts, name: 'ends_at', label: 'Ends at' }),
            }),
        );
        for (const label of ['Starts at', 'Ends at']) {
            const box = screen.getByLabelText(label).parentElement!;
            expect(box.style.getPropertyValue('--input-width')).toBe('10rem');
        }
        await fireEvent.click(screen.getByRole('button', { name: 'Choose a date for Ends at' }));
        expect(await screen.findByRole('grid', { name: 'March 2027' })).toBeTruthy();
    });
});
