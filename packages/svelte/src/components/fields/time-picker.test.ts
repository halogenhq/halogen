// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import BareTimePickerField from '@/components/fields/time-picker.svelte';
import { base, controlled, framed } from '@/test/fields';

const TimePickerField = framed(BareTimePickerField);

afterEach(cleanup);

describe('TimePickerField', () => {
    // A segmented box stacked under a stepped select of the same form ended 5 px short of it.
    it("starts the designed input at a stepped time's width, which its segments may grow past", () => {
        controlled('18:30:00', (props) => part(TimePickerField, { component: base, ...props }));
        const time = screen.getByRole('group', { name: 'Title' }).classList;
        expect([...time]).toEqual(expect.arrayContaining(['min-w-28', 'w-fit']));
    });
});
