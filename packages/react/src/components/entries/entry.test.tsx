// @vitest-environment jsdom
import type { EntryComponent, TextEntry } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { usePage } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { EntryView } from '@/components/entries/entry';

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

    it('describes its value with its tooltip, on a button or on its link', () => {
        const component = { ...entry, tooltip: 'Since launch' };
        render(<EntryView component={component} value={42} />);
        const button = screen.getByRole('button', { name: '42' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(button.getAttribute('aria-describedby'));
        cleanup();
        render(<EntryView component={component} value={42} url="https://example.com/views" />);
        const link = screen.getByRole('link', { name: '42' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(link.getAttribute('aria-describedby'));
        expect(screen.queryByRole('button')).toBeNull();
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
        expect(group.querySelector('.text-end')?.querySelector('p')?.textContent).toBe('42');
        cleanup();
        render(<EntryView component={{ ...entry, inlineLabel: true }} value={42} />);
        expect(screen.getByRole('group', { name: 'Views' }).dataset.orientation).toBe('horizontal');
    });

    it('formats its value as a text column does', () => {
        const status: TextEntry = {
            ...entry,
            badge: true,
            labels: [{ value: 'review', label: 'In review' }],
            colors: [{ value: 'review', color: 'warning' }],
        };
        render(<EntryView component={{ component: 'TextEntry', ...status }} value="review" />);
        expect(screen.getByText('In review').className).toContain('bg-warning-subtle');
        cleanup();
        const numeric = { ...entry, numeric: { decimalPlaces: 2 }, suffix: ' min' };
        expect(shown(1234.5, numeric)).toBe(`${(1234.5).toLocaleString(undefined, { minimumFractionDigits: 2 })} min`);
        cleanup();
        const day = new Date('2026-03-04T00:00:00Z').toLocaleString(undefined, {
            dateStyle: 'medium',
            timeZone: 'UTC',
        });
        expect(shown('2026-03-04', { ...entry, format: 'date' })).toBe(day);
    });

    it('shows a list as a line, one item per line, or bullet points, up to its limit', () => {
        expect(shown(['rust', 'react', 'inertia'], { ...entry, limitList: 2 })).toBe('rust, react and 1 more');
        cleanup();
        render(<EntryView component={{ ...entry, bulleted: true }} value={['rust', 'react']} />);
        expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual(['rust', 'react']);
        cleanup();
        expect(shown([], { ...entry, placeholder: 'No tags' })).toBe('No tags');
    });

    it('copies its value with a button beside its link', () => {
        render(<EntryView component={{ ...entry, copyable: true }} value={42} url="/views" />);
        const button = screen.getByRole('button', { name: 'Copy Views' });
        expect(screen.getByRole('link', { name: '42' }).contains(button)).toBe(false);
    });

    it('shows a boolean as an icon', () => {
        render(
            <EntryView
                component={{ component: 'IconEntry', name: 'published', label: 'Published', boolean: true }}
                value
            />,
        );
        expect(screen.getByRole('img', { name: 'Yes' })).toBeTruthy();
    });

    it('shows a map as a table of keys and values', () => {
        render(
            <EntryView
                component={{ component: 'KeyValueEntry', name: 'meta', label: 'Meta', keyLabel: 'Setting' }}
                value={{ theme: 'dark', size: null }}
            />,
        );
        expect(screen.getByRole('columnheader', { name: 'Setting' })).toBeTruthy();
        expect(screen.getByRole('columnheader', { name: 'Value' })).toBeTruthy();
        expect(screen.getAllByRole('row').map((row) => row.textContent)).toEqual([
            'SettingValue',
            'themedark',
            'size—',
        ]);
    });

    it('shows an image, described by its alt, or its placeholder', () => {
        const cover = { component: 'ImageEntry', name: 'cover', label: 'Cover', alt: 'The cover' } as const;
        render(<EntryView component={cover} value="https://example.com/cover.png" />);
        const image = screen.getByRole('img', { name: 'The cover' });
        expect(image.getAttribute('src')).toBe('https://example.com/cover.png');
        expect((image as HTMLImageElement).style.height).toBe('128px');
        cleanup();
        render(<EntryView component={{ ...cover, placeholder: 'No cover' }} value={null} />);
        expect(screen.getByText('No cover')).toBeTruthy();
    });
});

describe('a date and time entry in the panel’s zone', () => {
    const browser = process.env.TZ;

    afterEach(() => {
        if (browser === undefined) delete process.env.TZ;
        else process.env.TZ = browser;
        vi.mocked(usePage).mockReset();
    });

    // The panel runs on Hanoi time, seven hours ahead of UTC, in browsers of other zones.
    it.each(['UTC', 'America/New_York', 'Asia/Tokyo'])('keeps a wall time’s clock in a %s browser', (zone) => {
        process.env.TZ = zone;
        const page = usePage();
        vi.mocked(usePage).mockReturnValue({
            ...page,
            props: { ...page.props, panel: { ...page.props.panel, timezone: 'Asia/Ho_Chi_Minh' } },
        });
        const expected = new Date('2026-03-04T09:30:00Z').toLocaleString(undefined, {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: 'UTC',
        });
        expect(shown('2026-03-04T09:30:00', { ...entry, format: 'dateTime' })).toBe(expected);
    });
});
