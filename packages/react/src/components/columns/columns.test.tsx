// @vitest-environment jsdom
import type { ImageColumn, ResourceRecord, TextColumn } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { usePage } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ImageColumnCell } from '@/components/columns/image-column';
import { TextColumnCell } from '@/components/columns/text-column';

afterEach(cleanup);

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

function text(column: Partial<TextColumn>, value: unknown, record: ResourceRecord = {}) {
    return render(<TextColumnCell column={{ ...base, ...column }} value={value} record={record} />).container
        .textContent;
}

describe('TextColumnCell', () => {
    it('shows money in its currency, between its prefix and suffix', () => {
        const amount = new Intl.NumberFormat(undefined, { style: 'currency', currency: 'EUR' }).format(12.5);
        expect(text({ numeric: { currency: 'EUR' }, prefix: '~', suffix: ' net' }, 12.5)).toBe(`~${amount} net`);
    });

    it('shows a value’s label', () => {
        expect(text({ labels: [{ value: 'review', label: 'In review' }] }, 'review')).toBe('In review');
        cleanup();
        expect(text({ labels: [{ value: 'review', label: 'In review' }] }, 'draft')).toBe('draft');
    });

    it('shows a boolean as yes or no, unless a label names it', () => {
        expect(text({}, true)).toBe('Yes');
        cleanup();
        expect(text({}, false)).toBe('No');
        cleanup();
        expect(text({ labels: [{ value: true, label: 'Has an agenda' }] }, true)).toBe('Has an agenda');
    });

    it('shows the default, or else the placeholder, for a missing value', () => {
        expect(text({ default: 'draft', labels: [{ value: 'draft', label: 'Draft' }] }, null)).toBe('Draft');
        cleanup();
        expect(text({ placeholder: 'Not set' }, '')).toBe('Not set');
        cleanup();
        expect(text({}, undefined)).toBe('—');
    });

    it('lists items, the first ones when limited', () => {
        expect(text({}, ['rust', 'react'])).toBe('rust, react');
        cleanup();
        expect(text({ list: true, limitList: 1 }, ['rust', 'react', 'laravel'])).toBe('rustand 2 more');
    });

    it('describes the value with its tooltip, on a button around it', () => {
        render(<TextColumnCell column={{ ...base, tooltip: 'Counted from the content' }} value="5 min" record={{}} />);
        const button = screen.getByRole('button', { name: '5 min' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(button.getAttribute('aria-describedby'));
    });

    it('shows the record’s description below the value', () => {
        expect(text({ description: 'slug' }, 'Hello', { slug: 'hello' })).toBe('Hellohello');
    });
});

describe('a date and time column in the panel’s zone', () => {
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
        const shown = (text: string, timeZone: string) =>
            new Date(text).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short', timeZone });
        expect(text({ format: 'dateTime' }, '2026-03-04T09:30:00')).toBe(shown('2026-03-04T09:30:00Z', 'UTC'));
        cleanup();
        expect(text({ format: 'dateTime' }, '2026-03-04T09:30:00Z'), 'an instant shows in the panel’s zone').toBe(
            shown('2026-03-04T09:30:00Z', 'Asia/Ho_Chi_Minh'),
        );
    });
});

describe('ImageColumnCell', () => {
    const image = (column: Partial<ImageColumn>, value: unknown) =>
        render(<ImageColumnCell column={{ ...base, ...column }} value={value} record={{}} />).container;

    it('describes each image, or marks it decorative', () => {
        expect(image({ alt: 'Cover' }, '/cover.png').querySelector('img')?.getAttribute('alt')).toBe('Cover');
        cleanup();
        expect(image({ decorative: true }, '/cover.png').querySelector('img')?.getAttribute('alt')).toBe('');
    });

    it('stacks the first images of a list', () => {
        const avatars = image({ alt: 'Member', stacked: true, limit: 2 }, ['/a.png', '/b.png', '/c.png']);
        expect(avatars.querySelectorAll('img')).toHaveLength(2);
        expect(avatars.textContent).toBe('and 1 more');
    });

    it('shows the default image for a missing value', () => {
        const cover = image({ decorative: true, defaultUrl: '/default.png' }, null);
        expect(cover.querySelector('img')?.getAttribute('src')).toBe('/default.png');
    });
});
