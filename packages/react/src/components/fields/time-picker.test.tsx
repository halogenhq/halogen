// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { TimePickerField } from '@/components/fields/time-picker';
import { base, controlled, native } from '@/test/fields';

afterEach(cleanup);

describe('TimePickerField', () => {
    it('shows the time, without seconds when it asks, and writes it or null when empty', () => {
        const component = { ...native, withoutSeconds: true };
        const { onChange } = controlled('18:30:00', (props) => <TimePickerField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '18:30');
        expect(input.getAttribute('step')).toBe('60');
        fireEvent.change(input, { target: { value: '09:15' } });
        expect(onChange).toHaveBeenLastCalledWith('09:15');
        fireEvent.change(input, { target: { value: '' } });
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it('sizes each segment of the designed input to its text, which an input otherwise takes from its size', () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' });
        expect(time.className).toContain(
            '[&_[data-slot=time-input-segment]:not([data-type=literal])]:field-sizing-content',
        );
    });

    // A segmented box stacked under a stepped select of the same form ended 5 px short of it.
    it("starts the designed input at a stepped time's width, which its segments may grow past", () => {
        controlled('18:30:00', (props) => <TimePickerField component={base} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' }).classList;
        expect([...time]).toEqual(expect.arrayContaining(['min-w-field-time', 'w-fit']));
        expect(time).not.toContain('min-w-0');
    });

    it('steps each part of the designed input with the arrow keys', () => {
        const component = { ...base, withoutSeconds: true };
        const { onChange } = controlled('18:30:00', (props) => <TimePickerField component={component} {...props} />);
        const time = screen.getByRole('group', { name: 'Title' });
        expect(time.id).toBe('title');
        fireEvent.keyDown(screen.getByRole('spinbutton', { name: /minute/i }), { key: 'ArrowUp' });
        expect(onChange).toHaveBeenLastCalledWith('18:31');
    });

    // P72: the registry's merge keeps its fit beside a width it doesn't know, which sorts before it, and a field gives
    // its children its full width, so the time's width took neither until it was important.
    it("takes the time's width as an important utility, over the registry's fit and its field's full width", () => {
        controlled(null, (props) => <TimePickerField component={{ ...base, minutesStep: 30 }} {...props} />);
        const trigger = screen.getByLabelText('Title');
        expect([...trigger.classList]).toEqual(expect.arrayContaining(['w-field-time!', 'max-w-full']));
        expect([...trigger.classList]).not.toContain('w-field-time');
    });

    it('lists the times its steps allow within its bounds', async () => {
        const component = { ...base, minutesStep: 30, minTime: '09:00:00', maxTime: '11:00:00' };
        const { onChange } = controlled(null, (props) => <TimePickerField component={component} {...props} />);
        fireEvent.click(screen.getByLabelText('Title'));
        const times = await screen.findAllByRole('option');
        expect(times.map((option) => option.textContent?.replace(/\s/g, ' '))).toEqual([
            '09:00 AM',
            '09:30 AM',
            '10:00 AM',
            '10:30 AM',
            '11:00 AM',
        ]);
        fireEvent.click(times[1]);
        expect(onChange).toHaveBeenLastCalledWith('09:30:00');
    });
});
