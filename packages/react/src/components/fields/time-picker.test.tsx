// @vitest-environment jsdom
import { cleanup, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { TimePickerField as BareTimePickerField } from '@/components/fields/time-picker';
import { base, controlled, framed } from '@/test/fields';

const TimePickerField = framed(BareTimePickerField);

afterEach(cleanup);

describe('TimePickerField', () => {
    // A segmented box stacked under a stepped select of the same form ended 5 px short of it.
    it("starts the designed input at a stepped time's width, which its segments may grow past", () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' }).classList;
        expect([...time]).toEqual(expect.arrayContaining(['min-w-28', 'w-fit']));
    });
});
