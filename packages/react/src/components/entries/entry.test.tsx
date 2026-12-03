// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { EntryView } from '@/components/entries/entry';
import type { EntryComponent } from '@/types';

afterEach(cleanup);

const entry: EntryComponent = { component: 'TextEntry', name: 'views', label: 'Views' };

function shown(value: unknown, component: EntryComponent = entry) {
    render(<EntryView component={component} value={value} />);
    return screen.getByRole('group', { name: component.label }).querySelector('p')?.textContent;
}

describe('EntryView', () => {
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
        render(<EntryView component={{ ...entry, helperText: 'Since launch.' }} value={1} />);
        expect(screen.queryByRole('textbox')).toBeNull();
        expect(screen.getByText('Since launch.')).toBeTruthy();
    });

    it('links its value to its URL, in a new tab when it asks', () => {
        render(<EntryView component={entry} value={42} url="https://example.com/views" />);
        const link = screen.getByRole('link', { name: '42' });
        expect(link.getAttribute('href')).toBe('https://example.com/views');
        expect(link.getAttribute('target')).toBeNull();
        cleanup();
        render(<EntryView component={{ ...entry, shouldOpenUrlInNewTab: true }} value={42} url="/views" />);
        expect(screen.getByRole('link', { name: '42' }).getAttribute('target')).toBe('_blank');
    });

    it('keeps a hidden label for screen readers, and lays an inline one beside the value', () => {
        render(<EntryView component={{ ...entry, hiddenLabel: true, alignment: 'end' }} value={42} />);
        const group = screen.getByRole('group', { name: 'Views' });
        expect(screen.getByText('Views').className).toContain('sr-only');
        expect(group.querySelector('p')?.parentElement?.className).toContain('text-end');
        cleanup();
        render(<EntryView component={{ ...entry, inlineLabel: true }} value={42} />);
        expect(screen.getByRole('group', { name: 'Views' }).dataset.orientation).toBe('horizontal');
    });
});
