// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { TextEntryView } from '@/components/entries/text-entry';
import type { TextEntry } from '@/types';

afterEach(cleanup);

const entry: TextEntry = { name: 'views', label: 'Views' };

function shown(value: unknown, component: TextEntry = entry) {
    render(<TextEntryView component={component} value={value} />);
    return screen.getByRole('group', { name: component.label }).querySelector('p')?.textContent;
}

describe('TextEntryView', () => {
    it.each([
        ['a number', 42, '42'],
        ['a boolean', true, 'Yes'],
        ['a list', ['rust', 'react'], 'rust, react'],
        ['an object', { a: 1 }, '{"a":1}'],
    ])('shows %s', (_name, value, expected) => {
        expect(shown(value)).toBe(expected);
    });

    it('shows an instant in the viewer’s locale', () => {
        const value = '2026-12-02T10:30:00Z';
        const expected = new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
        expect(shown(value)).toBe(expected);
    });

    it('shows its placeholder, or a dash, without a value', () => {
        expect(shown(undefined, { ...entry, placeholder: 'Not saved yet' })).toBe('Not saved yet');
        cleanup();
        expect(shown(null)).toBe('—');
    });

    it('has no control', () => {
        render(<TextEntryView component={{ ...entry, helperText: 'Since launch.' }} value={1} />);
        expect(screen.queryByRole('textbox')).toBeNull();
        expect(screen.getByText('Since launch.')).toBeTruthy();
    });
});
