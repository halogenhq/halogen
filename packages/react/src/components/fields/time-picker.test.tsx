// @vitest-environment jsdom
import { cleanup, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { TimePickerField as BareTimePickerField } from '@/components/fields/time-picker';
import { base, controlled, framed } from '@/test/fields';

const TimePickerField = framed(BareTimePickerField);

afterEach(cleanup);

describe('TimePickerField', () => {
    it('sizes each segment of the designed input to its text, which an input otherwise takes from its size', () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        for (const segment of screen.getAllByRole('spinbutton')) {
            expect(segment.className.split(' ')).toContain('field-sizing-content');
        }
    });

    // A segmented box stacked under a stepped select of the same form ended 5 px short of it.
    it("starts the designed input at a stepped time's width, which its segments may grow past", () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' }).classList;
        expect([...time]).toEqual(expect.arrayContaining(['min-w-28', 'w-fit']));
    });

    // P72: the registry's merge keeps its fit beside a width it doesn't know, which sorts before it, and a field gives
    // its children its full width, so the time's width took neither until it was important.
    it("takes the time's width as an important utility, over the registry's fit and its field's full width", () => {
        controlled(null, (props) => <TimePickerField component={{ ...base, minutesStep: 30 }} {...props} />);
        const trigger = screen.getByLabelText('Title');
        expect([...trigger.classList]).toEqual(expect.arrayContaining(['w-28!', 'max-w-full']));
        expect([...trigger.classList]).not.toContain('w-28');
    });
});
