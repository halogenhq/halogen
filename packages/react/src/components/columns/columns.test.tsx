// @vitest-environment jsdom
import {
    type Column,
    type CustomColumn,
    type CustomColumnProps,
    type FileDetails,
    type IconColumn,
    type ImageColumn,
    type ProgressColumn,
    type SparklineColumn,
    type ResourceRecord,
    type TextColumn,
} from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { http, usePage } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { CheckboxColumnCell } from '@/components/columns/checkbox-column';
import { ColorColumnCell } from '@/components/columns/color-column';
import { ColumnCell } from '@/components/columns/column-cell';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { SelectColumnCell } from '@/components/columns/select-column';
import { TextColumnCell } from '@/components/columns/text-column';
import { TextInputColumnCell } from '@/components/columns/text-input-column';
import { ToggleColumnCell } from '@/components/columns/toggle-column';
import { catalogOf } from '@/test/catalog';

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

    it('shows the initials of a person before the name, out of its accessible text', () => {
        render(<TextColumnCell column={{ ...base, avatar: true }} value="Bao Le" record={{}} />);
        const avatar = screen.getByText('BL').closest('[data-slot="avatar"]')!;
        expect(avatar.getAttribute('aria-hidden')).toBe('true');
        expect(screen.getByText('Bao Le')).toBeTruthy();
    });

    it('shows a boolean as yes or no, unless a label names it', () => {
        expect(text({}, true)).toBe('Yes');
        cleanup();
        expect(text({}, false)).toBe('No');
        cleanup();
        expect(text({ labels: [{ value: true, label: 'Has an agenda' }] }, true)).toBe('Has an agenda');
    });

    it('holds a lazy column’s place until its row holds the value', () => {
        const { container } = render(
            <TextColumnCell column={{ ...base, lazy: true }} value={undefined} record={{ id: 1 }} />,
        );
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(container.textContent).toBe('Loading Value…');
        cleanup();
        expect(text({ lazy: true }, 1280, { id: 1, value: 1280 })).toBe('1280');
    });

    it('shows the default, or else the placeholder, for a missing value', () => {
        expect(text({ default: 'draft', labels: [{ value: 'draft', label: 'Draft' }] }, null)).toBe('Draft');
        cleanup();
        expect(text({ placeholder: 'Not set' }, '')).toBe('Not set');
        cleanup();
        expect(text({}, undefined)).toBe('—Empty');
    });

    it('links a phone number, and shows any other text as it is', async () => {
        text({ phone: 'international' }, '+842438260199');
        const link = await screen.findByRole('link', { name: '+84 24 3826 0199' });
        expect(link.getAttribute('href')).toBe('tel:+842438260199');
        cleanup();
        text({ phone: 'national' }, '+842438260199');
        await screen.findByRole('link', { name: '024 3826 0199' });
        cleanup();
        text({ phone: 'international' }, 'ask at the desk');
        await vi.dynamicImportSettled();
        expect(screen.getByText('ask at the desk')).toBeTruthy();
        expect(screen.queryByRole('link')).toBeNull();
    });

    it('links no phone number inside a link of the cell’s own', async () => {
        const column = { ...base, phone: 'national' as const };
        render(
            <TextColumnCell
                column={column}
                value="+842438260199"
                record={{}}
                link={(content) => <a href="/venues/1">{content}</a>}
            />,
        );
        expect((await screen.findByText('024 3826 0199')).closest('a')?.getAttribute('href')).toBe('/venues/1');
        expect(screen.getAllByRole('link')).toHaveLength(1);
    });

    it('lists items, the first ones when limited', () => {
        expect(text({}, ['rust', 'react'])).toBe('rust, react');
        cleanup();
        expect(text({ limitList: 2, wrap: true }, ['rust', 'react', 'laravel'])).toBe('rust, react and 1 more');
        cleanup();
        expect(text({ list: true, limitList: 1 }, ['rust', 'react', 'laravel'])).toBe('rust and 2 more');
    });

    it("starts an expandable list's button where the list starts", () => {
        text({ list: true, limitList: 1, expandableLimitedList: true }, ['rust', 'react']);
        expect(screen.getByRole('button', { name: 'Show 1 more' }).classList).toContain('px-0');
    });

    it('clamps wrapped text and rich text to their lines, and a line that does not wrap to none', () => {
        const cell = (column: Partial<TextColumn>) => {
            const { container } = render(
                <TextColumnCell column={{ ...base, lineClamp: 2, ...column }} value="A long note" record={{}} />,
            );
            const clamped = container.querySelector<HTMLElement>('.line-clamp-\\(--lines\\)');
            return clamped && [clamped.textContent, clamped.style.getPropertyValue('--lines')];
        };
        expect(cell({ wrap: true })).toEqual(['A long note', '2']);
        cleanup();
        expect(cell({ html: true })).toEqual(['A long note', '2']);
        cleanup();
        expect(cell({})).toBeNull();
    });

    it('describes the value with its tooltip, on a button around it', () => {
        render(<TextColumnCell column={{ ...base, tooltip: 'Counted from the content' }} value="5 min" record={{}} />);
        const button = screen.getByRole('button', { name: '5 min' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(button.getAttribute('aria-describedby'));
    });

    it('shows the record’s description below the value', () => {
        const column = { ...base, component: 'TextColumn', description: 'slug' } as Column;
        const { container } = render(<ColumnCell column={column} value="Hello" record={{ slug: 'hello' }} />);
        expect(container.textContent).toBe('Hellohello');
    });

    it('takes the tooltip, color, icon and description that the row carries for the cell', async () => {
        const record: ResourceRecord = {
            $cells: {
                value: { tooltip: 'ada@example.com', color: 'danger', icon: 'pin', description: 'Two left' },
            },
        };
        const { container } = render(
            <ColumnCell
                column={{ ...base, component: 'TextColumn', color: 'gray' } as Column}
                value="Ada"
                record={record}
            />,
        );
        const button = screen.getByRole('button', { name: 'Ada' });
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe('ada@example.com');
        expect(button.querySelector('.color-danger')).not.toBeNull();
        await waitFor(() => expect(container.querySelector('.lucide-pin')).not.toBeNull());
        expect(screen.getByText('Two left').classList).toContain('text-muted-foreground');
    });

    it("shows a value's icon in its badge, or before its text in place of the column's", async () => {
        const icons = [{ value: 'review', icon: 'eye' as const }];
        const badge = render(
            <TextColumnCell column={{ ...base, badge: true, icon: 'pin', icons }} value={'review'} record={{}} />,
        );
        await waitFor(() => expect(badge.container.querySelector('[data-halogen-badge] .lucide-eye')).not.toBeNull());
        expect(badge.container.querySelector('.lucide-pin')).toBeNull();
        cleanup();
        const plain = render(<TextColumnCell column={{ ...base, icon: 'pin', icons }} value={'review'} record={{}} />);
        await waitFor(() => expect(plain.container.querySelector('.lucide-eye')).not.toBeNull());
        expect(plain.container.querySelector('.lucide-pin')).toBeNull();
        cleanup();
        const other = render(<TextColumnCell column={{ ...base, icon: 'pin', icons }} value={'draft'} record={{}} />);
        await waitFor(() => expect(other.container.querySelector('.lucide-pin')).not.toBeNull());
        cleanup();
        const record: ResourceRecord = { $cells: { value: { icon: 'zap' } } };
        const own = render(
            <TextColumnCell column={{ ...base, badge: true, icons }} value={'review'} record={record} />,
        );
        await waitFor(() => expect(own.container.querySelector('[data-halogen-badge] .lucide-zap')).not.toBeNull());
        expect(own.container.querySelector('.lucide-eye')).toBeNull();
    });

    it('gives each badge of a list the icon of its value', async () => {
        const icons = [{ value: 'rust', icon: 'cog' as const }];
        const { container } = render(
            <TextColumnCell column={{ ...base, badge: true, icons }} value={['rust', 'ops']} record={{}} />,
        );
        await waitFor(() => expect(container.querySelector('.lucide-cog')).not.toBeNull());
        const badges = [...container.querySelectorAll('[data-halogen-badge]')];
        expect(badges.map((badge) => badge.querySelectorAll('svg').length)).toEqual([1, 0]);
    });

    // P72: beside its label on a card, the value's text sets its baseline, which the icon would set at its bottom edge.
    it('takes its baseline from its text rather than from its icon, and keeps its copy button in their middle', async () => {
        const { container } = render(
            <TextColumnCell column={{ ...base, icon: 'pin', copyable: true }} value="Ada" record={{}} />,
        );
        await waitFor(() => expect(container.querySelector('.lucide-pin')).not.toBeNull());
        const icon = container.querySelector('.lucide-pin')!;
        expect(icon.classList).toContain('self-center');
        expect(icon.parentElement!.className.split(' ')).toContain('items-baseline');
        expect(icon.parentElement!.textContent).toBe('Ada');
        const copy = screen.getByRole('button', { name: 'Copy Value' });
        expect(copy.parentElement!.className.split(' ')).toContain('items-center');
    });

    it('cuts the text after its words, with the whole text in a tooltip', () => {
        render(<TextColumnCell column={{ ...base, words: 3 }} value="What a year of Rust" record={{}} />);
        expect(screen.getByText('What a year…')).toBeTruthy();
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe('What a year of Rust');
    });

    it('splits text at its separator, and lists items as bullet points', () => {
        render(<TextColumnCell column={{ ...base, separator: ',', bulleted: true }} value="rust, ops" record={{}} />);
        expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual(['rust', 'ops']);
    });

    it('offers to show the items that the list cuts, and to hide them again', () => {
        const column = { ...base, limitList: 1, expandableLimitedList: true };
        const { container } = render(<TextColumnCell column={column} value={['rust', 'ops', 'async']} record={{}} />);
        fireEvent.click(screen.getByRole('button', { name: 'Show 2 more' }));
        expect(container.textContent).toBe('rust, ops, asyncShow less');
        fireEvent.click(screen.getByRole('button', { name: 'Show less' }));
        expect(screen.getByRole('button', { name: 'Show 2 more' }).getAttribute('aria-expanded')).toBe('false');
    });

    it('shows each item of a badge column as a status badge', () => {
        render(
            <TextColumnCell
                column={{ ...base, badge: true, colors: [{ value: 'review', color: 'warning' }] }}
                value={['review', 'draft']}
                record={{}}
            />,
        );
        const review = screen.getByText('review').closest('[data-halogen-badge]');
        expect(review?.getAttribute('data-halogen-color')).toBe('warning');
        expect(screen.getByText('draft').closest('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe(
            'gray',
        );
    });

    it('sets the size, weight and font of the text', () => {
        const { container } = render(
            <TextColumnCell
                column={{ ...base, size: 'lg', weight: 'bold', fontFamily: 'mono' }}
                value="slug"
                record={{}}
            />,
        );
        expect(container.querySelector('.text-lg.font-bold.font-mono')).not.toBeNull();
    });

    it('shows a moment’s date on hover, in the column’s own time zone', () => {
        render(
            <TextColumnCell
                column={{ ...base, format: 'since', dateTooltip: 'dateTime', timezone: 'America/New_York' }}
                value="2026-03-04T20:00:00Z"
                record={{}}
            />,
        );
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, {
                dateStyle: 'medium',
                timeStyle: 'short',
                timeZone: 'America/New_York',
            }),
        );
    });
});

registerHalogenComponent('ReadingTime', () =>
    Promise.resolve({ default: ({ value }: CustomColumnProps<null, number>) => <span>{`${value} min`}</span> }),
);

describe('a host’s column', () => {
    const column: CustomColumn = {
        ...base,
        component: 'ReadingTime',
        custom: 'column',
        props: null,
        name: 'reading_time',
        label: 'Reading time',
        lazy: true,
    };

    it('holds a lazy column’s place until its row holds the value, then hands the component the value', async () => {
        const { container } = render(<ColumnCell column={column} value={undefined} record={{ id: 1 }} />);
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(container.textContent).toBe('Loading Reading time…');
        cleanup();
        render(<ColumnCell column={column} value={7} record={{ id: 1, reading_time: 7 }} />);
        expect(await screen.findByText('7 min')).toBeTruthy();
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

    it.each(['UTC', 'America/New_York'])('keeps a time of day’s clock in a %s browser, without its seconds', (zone) => {
        process.env.TZ = zone;
        expect(text({ format: 'time' }, '18:30:00')).toBe('6:30 PM');
        cleanup();
        expect(text({ format: 'time', timeStyle: 'medium' }, '18:30:00'), 'seconds at a longer style').toBe(
            '6:30:00 PM',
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

    it('keeps the place of an image that a record lacks, and says so', () => {
        const empty = image({ alt: 'Cover' }, null);
        expect(empty.querySelector('img')).toBeNull();
        expect(empty.textContent).toBe('No image');
        cleanup();
        expect(image({ defaultUrl: '/none.png' }, null).querySelector('img')?.getAttribute('src')).toBe('/none.png');
    });

    it('opens the images that the server checked, those past its limit too, and shows any other', async () => {
        const photo = (name: string): FileDetails => ({ name, type: 'image/png', viewer: 'image', url: `/${name}` });
        const photos = image({ alt: 'Hall', openable: true, limit: 2 }, [photo('a.png'), '/plan.svg', photo('b.png')]);
        expect([...photos.querySelectorAll('img')].map((shown) => shown.getAttribute('src'))).toEqual([
            '/a.png',
            '/plan.svg',
        ]);
        expect(screen.getAllByRole('button')).toHaveLength(1);
        fireEvent.click(screen.getByRole('button', { name: 'Open Hall, 1 of 2' }));
        await act(() => vi.dynamicImportSettled());
        fireEvent.click(screen.getByRole('button', { name: 'Next file' }));
        expect(screen.getByRole('dialog', { name: 'b.png' })).toBeTruthy();
    });

    it('opens a stack of images at its first from one button', async () => {
        const photo = (name: string): FileDetails => ({ name, type: 'image/png', viewer: 'image', url: `/${name}` });
        image({ alt: 'Hall', openable: true, stacked: true }, [photo('a.png'), photo('b.png')]);
        fireEvent.click(screen.getByRole('button', { name: 'Open Hall, 1 of 2' }));
        await act(() => vi.dynamicImportSettled());
        expect(screen.getByRole('dialog', { name: 'a.png' })).toBeTruthy();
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

    it('sizes, overlaps and rings the stacked images of a list', () => {
        const photos = image(
            { decorative: true, stacked: true, size: 32, imageWidth: 48, overlap: 12, ring: 3, wrap: true },
            ['/a.png', '/b.png'],
        );
        const [first, second] = photos.querySelectorAll('img');
        expect([first.style.width, first.style.height]).toEqual(['48px', '32px']);
        expect([first.style.marginInlineStart, second.style.marginInlineStart]).toEqual(['0px', '-12px']);
        expect(second.style.boxShadow).toBe('0 0 0 3px var(--color-background)');
        expect(photos.querySelector('.flex-wrap')).not.toBeNull();
    });
});

describe('SparklineColumnCell', () => {
    const views: SparklineColumn & { component: 'SparklineColumn' } = { ...base, component: 'SparklineColumn' };
    const cell = (value: unknown, record: ResourceRecord = {}, column: Partial<SparklineColumn> = {}) =>
        render(<ColumnCell column={{ ...views, ...column }} value={value} record={record} />).container;

    it('draws a line of the values, read as the lowest, the highest and the last', () => {
        cell([2, 1200, 5]);
        const line = screen.getByRole('img', { name: 'Lowest 2, highest 1,200, last 5' });
        expect(line.querySelector('polyline')?.getAttribute('points')?.split(' ')).toHaveLength(3);
    });

    it('draws a single value as a level line', () => {
        cell([4]);
        const points = screen.getByRole('img').querySelector('polyline')?.getAttribute('points')?.split(' ') ?? [];
        expect(points.map((point) => point.split(',')[1])).toEqual(['29', '29']);
    });

    it('shows the placeholder without values', () => {
        expect(cell([], {}, { placeholder: 'No views' }).textContent).toBe('No views');
        expect(screen.queryByRole('img')).toBeNull();
    });
});

describe('ProgressColumnCell', () => {
    const seats: ProgressColumn & { component: 'ProgressColumn' } = {
        ...base,
        component: 'ProgressColumn',
        label: 'Reserved seats',
    };
    const cell = (value: unknown, record: ResourceRecord = {}, column: Partial<ProgressColumn> = {}) =>
        render(<ColumnCell column={{ ...seats, ...column }} value={value} record={record} />).container;

    it('fills a bar toward the record’s own maximum, named by the column and read as its text', () => {
        const row = cell(6, { $maxValues: { value: 80 } }, { maxValue: 100 });
        const bar = screen.getByRole('progressbar', { name: 'Reserved seats' });
        expect(bar.getAttribute('aria-valuenow')).toBe('6');
        expect(bar.getAttribute('aria-valuemax')).toBe('80');
        expect(bar.getAttribute('aria-valuetext')).toBe('6 of 80');
        expect(row.textContent).toBe('6 of 80');
    });

    it('keeps the value as it is above its maximum and below zero, where the bar stops', () => {
        for (const [value, at] of [
            [96, '80'],
            [-4, '0'],
        ] as const) {
            expect(cell(value, {}, { maxValue: 80 }).textContent).toBe(`${value} of 80`);
            expect(screen.getByRole('progressbar').getAttribute('aria-valuenow')).toBe(at);
            cleanup();
        }
    });

    it('shows the value alone without a maximum above zero, and the placeholder without a value', () => {
        expect(cell(6, { $maxValues: { value: 0 } }).textContent).toBe('6');
        expect(screen.queryByRole('progressbar')).toBeNull();
        cleanup();
        expect(cell(6).textContent).toBe('6');
        cleanup();
        expect(cell(null, {}, { maxValue: 80, placeholder: 'Not started' }).textContent).toBe('Not started');
    });

    it('colors the bar by the share of its maximum', () => {
        const thresholds = [{ from: 100, color: 'danger' as const }];
        const color = (value: number, column?: Partial<ProgressColumn>) => {
            cell(value, {}, { maxValue: 80, ...column });
            const bar = screen.getByRole('progressbar').querySelector<HTMLElement>('[data-slot="progress-track"]')!;
            cleanup();
            return bar.style.getPropertyValue('--primary');
        };
        expect([color(6), color(80), color(80, { thresholds })]).toEqual([
            'var(--chart-1)',
            'var(--success)',
            'var(--destructive)',
        ]);
    });

    it('shows the description that the row carries under the bar, outside the row’s link', () => {
        render(
            <ColumnCell
                column={{ ...seats, maxValue: 80 }}
                value={6}
                record={{ $cells: { value: { description: '4 held for sponsors' } } }}
                link={(content) => <a href="/admin/meetups/1">{content}</a>}
            />,
        );
        expect(screen.getByRole('link').querySelector('[role="progressbar"]')).not.toBeNull();
        expect(screen.getByText('4 held for sponsors').closest('a')).toBeNull();
    });
});

describe('IconColumnCell', () => {
    const icons = { ...base, icons: [{ value: 'students', icon: 'graduation-cap' as const }] };

    it('shows an icon for each item of a list, at its size', async () => {
        const { container } = render(
            <IconColumnCell column={{ ...icons, size: 'lg', wrap: true }} value={['students']} record={{}} />,
        );
        expect(
            (await screen.findByRole('img', { name: 'students' })).classList,
            '20 px, as the contract says',
        ).toContain('size-5');
        expect(container.querySelector('.flex-wrap')).not.toBeNull();
        cleanup();
        render(<IconColumnCell column={{ ...icons, size: 'md' }} value="students" record={{}} />);
        expect((await screen.findByRole('img', { name: 'students' })).classList, 'md is 18 px').toContain('size-4.5');
        cleanup();
        render(<IconColumnCell column={icons} value="students" record={{}} />);
        expect((await screen.findByRole('img', { name: 'students' })).classList, 'large by default').toContain(
            'size-5',
        );
    });

    it('draws the icon that its value names when it maps no icons, and leaves a value without one blank', async () => {
        render(<IconColumnCell column={base} value="graduation-cap" record={{}} />);
        expect(await screen.findByRole('img', { name: 'Graduation cap' })).toBeTruthy();
        cleanup();
        render(<IconColumnCell column={icons} value="graduation-cap" record={{}} />);
        expect(screen.queryByRole('img'), 'the mapping has no icon for it').toBeNull();
    });

    it('shows a dash for a value that names no icon', async () => {
        render(<IconColumnCell column={base} value="no-such-icon" record={{}} />);
        expect(await screen.findByText('—')).toBeTruthy();
    });

    it('draws false as a gray cross, and true as a success check, unless the column names their colors', () => {
        const color = (column: Partial<IconColumn>, value: boolean) => {
            render(<IconColumnCell column={{ ...base, boolean: true, ...column }} value={value} record={{}} />);
            const classes = [...screen.getByRole('img').classList];
            cleanup();
            return classes;
        };
        expect(color({}, false)).toContain('color-gray');
        expect(color({}, false)).not.toContain('color-danger');
        expect(color({}, true)).toContain('color-success');
        expect(color({ falseColor: 'danger' }, false)).toContain('color-danger');
    });

    it('takes the icon, color and tooltip that the row carries for the cell', async () => {
        const record: ResourceRecord = { $cells: { value: { icon: 'eye', color: 'warning', tooltip: 'Half full' } } };
        render(<IconColumnCell column={icons} value="students" record={record} />);
        const icon = await screen.findByRole('img', { name: 'students' });
        expect([...icon.classList]).toEqual(expect.arrayContaining(['lucide-eye', 'color-warning']));
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe('Half full');
    });
});

describe('ColorColumnCell', () => {
    it('shows each color as a swatch named by its text, with a copy button', () => {
        const { container } = render(
            <ColorColumnCell column={{ ...base, copyable: true }} value="#2563eb" record={{}} />,
        );
        expect(container.textContent).toBe('#2563eb');
        const swatch = container.querySelector<HTMLElement>('[aria-hidden]')!;
        expect(swatch.style.backgroundColor).toBe('rgb(37, 99, 235)');
        // The text sets the pair's baseline, which the empty swatch would set at its bottom edge.
        expect(swatch.parentElement!.className.split(' ')).toContain('items-baseline');
        expect(swatch.className.split(' ')).toContain('self-center');
        expect(screen.getByRole('button', { name: 'Copy Value' })).toBeTruthy();
    });
});

describe('ToggleColumnCell', () => {
    it('writes the flipped value, and shows the error of a write the server refused', () => {
        const write = vi.fn((_: unknown, onError: (message: string) => void) => onError('The value is invalid.'));
        render(<ToggleColumnCell column={base} value={false} record={{}} write={write} />);
        fireEvent.click(screen.getByRole('switch', { name: 'Value' }));
        expect(write).toHaveBeenCalledWith(true, expect.any(Function));
        expect(screen.getByRole('alert').textContent).toBe('The value is invalid.');
    });

    it('changes nothing without a write', () => {
        render(<ToggleColumnCell column={base} value record={{}} />);
        expect(screen.getByRole('switch', { name: 'Value' }).hasAttribute('data-disabled')).toBe(true);
    });
});

describe('CheckboxColumnCell', () => {
    it('writes the checked value', () => {
        const write = vi.fn();
        render(<CheckboxColumnCell column={base} value={false} record={{}} write={write} />);
        fireEvent.click(screen.getByRole('checkbox', { name: 'Value' }));
        expect(write).toHaveBeenCalledWith(true, expect.any(Function));
    });
});

describe('TextInputColumnCell', () => {
    it('writes a changed number on Enter, null for a cleared nullable one, and puts the value back on Escape', () => {
        const write = vi.fn();
        const column = { ...base, type: 'number' as const, nullable: true };
        render(<TextInputColumnCell column={column} value={5} record={{}} write={write} />);
        const input = screen.getByRole<HTMLInputElement>('spinbutton', { name: 'Value' });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(write).not.toHaveBeenCalled();
        fireEvent.change(input, { target: { value: '7.5' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(write).toHaveBeenLastCalledWith(7.5, expect.any(Function));
        fireEvent.change(input, { target: { value: '9007199254740993' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(write).toHaveBeenLastCalledWith('9007199254740993', expect.any(Function));
        fireEvent.change(input, { target: { value: '' } });
        fireEvent.blur(input);
        expect(write).toHaveBeenLastCalledWith(null, expect.any(Function));
        fireEvent.change(input, { target: { value: '9' } });
        fireEvent.keyDown(input, { key: 'Escape' });
        expect(input.value).toBe('5');
    });

    it('fills a column that sets a width', () => {
        const { container } = render(<TextInputColumnCell column={base} value="a" record={{}} write={vi.fn()} />);
        expect(container.firstElementChild!.classList).toContain('group-[:not([data-fluid])]/cell:w-full');
    });
});

describe('SelectColumnCell', () => {
    afterEach(() => vi.restoreAllMocks());

    it('shows the chosen option’s label', () => {
        const options = [
            { value: 'pending', label: 'Pending' },
            { value: 'approved', label: 'Approved' },
        ];
        render(<SelectColumnCell column={{ ...base, options }} value="approved" record={{}} write={vi.fn()} />);
        expect(screen.getByRole('combobox', { name: 'Value' }).textContent).toContain('Approved');
    });

    // T35.9: a searchable cell announces what its search finds in the panel's language, not UI SDK's English.
    it('reads as the chosen label, with no control, where the user may not change it', () => {
        const options = [
            { value: 'pending', label: 'Pending' },
            { value: 'approved', label: 'Approved' },
        ];
        for (const searchableOptions of [false, true]) {
            render(<SelectColumnCell column={{ ...base, options, searchableOptions }} value="approved" record={{}} />);
            expect(screen.queryByRole('button')).toBeNull();
            expect(screen.queryByRole('combobox')).toBeNull();
            expect(screen.getByText('Approved')).toBeTruthy();
            cleanup();
        }
    });

    it('shows the swatch that the server gave its value, and none for a value chosen since', () => {
        const options = [
            { value: 'pending', label: 'Pending' },
            { value: 'approved', label: 'Approved' },
        ];
        const served = { value: { color: 'info' as const } };
        const cell = (value: string, $cells: ResourceRecord['$cells']) => (
            <SelectColumnCell column={{ ...base, options }} value={value} record={{ $cells }} write={vi.fn()} />
        );
        const { container, rerender } = render(cell('pending', served));
        const swatch = () => container.querySelector<HTMLElement>('[style*="background"]');
        expect(swatch()!.style.background).toBe('var(--info)');
        expect([...swatch()!.parentElement!.classList]).toEqual(expect.arrayContaining(['items-center', 'gap-1.5']));
        rerender(cell('approved', served));
        expect(swatch()).toBeNull();
        rerender(cell('approved', { value: { color: 'success' } }));
        expect(swatch()!.style.background).toBe('var(--success)');
    });

    it("says how many options a searchable cell's search finds in the panel's language", async () => {
        vi.mocked(usePage).mockReturnValue({
            props: {
                panel: {
                    locale: 'vi',
                    catalogUrl: catalogOf({
                        'controls.results.one': ':count kết quả',
                        'controls.results.other': ':count kết quả',
                        'forms.fields.select.empty': 'Không có kết quả',
                    }),
                    formattingLocale: 'vi',
                },
                auth: { user: null },
            },
        } as unknown as ReturnType<typeof usePage>);
        const options = [
            { value: 'pending', label: 'Pending' },
            { value: 'approved', label: 'Approved' },
        ];
        render(
            <SelectColumnCell
                column={{ ...base, options, searchableOptions: true }}
                value="pending"
                record={{}}
                write={vi.fn()}
            />,
        );
        expect(screen.getByRole('button', { name: 'Value', description: 'Pending' })).toBeTruthy();
        fireEvent.click(screen.getByText('Pending'));
        const search = await screen.findByRole('combobox', { name: 'Search Value' });
        const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');
        fireEvent.input(search, { target: { value: 'appr' } });
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        fireEvent.input(search, { target: { value: 'zz' } });
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it('opens its options as wide as they need, with an empty search', async () => {
        const options = [
            { value: 'uncategorized', label: 'Uncategorized' },
            { value: 'news', label: 'News' },
        ];
        render(
            <SelectColumnCell
                column={{ ...base, options, searchableOptions: true }}
                value="news"
                record={{}}
                write={vi.fn()}
            />,
        );
        fireEvent.click(screen.getByText('News'));
        const search = await screen.findByRole('combobox', { name: 'Search Value' });
        expect((search as HTMLInputElement).value, 'the chosen label stays on the button').toBe('');
        expect(search.getAttribute('placeholder')).toBe('Search…');
        const popup = search.closest('[data-slot="combobox-content"]')!;
        expect([...popup.classList]).toEqual(
            expect.arrayContaining(['w-max', 'min-w-(--anchor-width)', 'max-w-(--available-width)']),
        );
        fireEvent.input(search, { target: { value: 'unc' } });
        fireEvent.keyDown(search, { key: 'Escape' });
        await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Search Value' })).toBeNull());
        fireEvent.click(screen.getByText('News'));
        const reopened = await screen.findByRole('combobox', { name: 'Search Value' });
        expect((reopened as HTMLInputElement).value, 'a new opening starts a new search').toBe('');
    });

    it('names a related record after a failed write and a reload, though the search left it out', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([{ value: '5', label: 'Go' }]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const write = vi.fn();
        const column = { ...base, relationship: { titleAttribute: 'name' } };
        const cell = (value: string, label: string) => (
            <SelectColumnCell
                column={column}
                value={value}
                record={{ $cells: { value: { label } } }}
                write={write}
                optionsUrl="/admin/posts/columns/value/options"
            />
        );
        const { rerender } = render(cell('3', 'Rust'));
        const trigger = (description: string) => screen.getByRole('button', { name: 'Value', description });
        expect(trigger('Rust').textContent).toContain('Rust');
        fireEvent.click(trigger('Rust'));
        fireEvent.click(await screen.findByRole('option', { name: 'Go' }));
        expect(write).toHaveBeenCalledWith('5', expect.any(Function));
        // The write failed, and the row holds its first record again, which the search's results leave out.
        rerender(cell('3', 'Rust'));
        expect(trigger('Rust').textContent).toContain('Rust');
        // A reload renames the record, and another moves the row to a record the cell hasn't shown.
        rerender(cell('3', 'Rust in production'));
        expect(trigger('Rust in production').textContent).toContain('Rust in production');
        rerender(cell('8', 'Zig'));
        expect(trigger('Zig').textContent).toContain('Zig');
    });
});

describe('a cell whose control has not loaded', () => {
    const select = { ...base, component: 'SelectColumn' } as const;
    const edit = { url: '', optionsUrl: '', slug: 'posts', keyName: 'id', key: '1', version: () => undefined };
    const pending = (column: object, value: unknown, record: ResourceRecord = {}) =>
        render(<ColumnCell column={{ ...select, ...column } as Column} value={value} record={record} edit={edit} />)
            .container.textContent;

    it('shows the label of its choice, whose width the control takes', async () => {
        const options = [{ value: '3', label: 'Company news' }];
        expect(pending({ options }, 3)).toBe('Company news');
        cleanup();
        expect(pending({ options, placeholder: 'Uncategorized' }, null)).toBe('Uncategorized');
        await act(() => vi.dynamicImportSettled());
    });
});
