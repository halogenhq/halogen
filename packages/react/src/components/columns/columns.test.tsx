// @vitest-environment jsdom
import {
    type Column,
    type CustomColumn,
    type CustomColumnProps,
    type IconColumn,
    type ImageColumn,
    type ProgressColumn,
    type SparklineColumn,
    type ResourceRecord,
    type TextColumn,
} from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { http } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ColumnCell } from '@/components/columns/column-cell';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { SelectColumnCell } from '@/components/columns/select-column';
import { TextColumnCell } from '@/components/columns/text-column';
afterEach(cleanup);

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

describe('TextColumnCell', () => {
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
    it('draws its icon beside its text', async () => {
        const { container } = render(
            <TextColumnCell column={{ ...base, icon: 'pin', copyable: true }} value="Ada" record={{}} />,
        );
        await waitFor(() => expect(container.querySelector('.lucide-pin')).not.toBeNull());
        const icon = container.querySelector('.lucide-pin')!;
        expect(icon.parentElement!.textContent).toBe('Ada');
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

describe('ImageColumnCell', () => {
    const image = (column: Partial<ImageColumn>, value: unknown) =>
        render(<ImageColumnCell column={{ ...base, ...column }} value={value} record={{}} />).container;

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
});

describe('ProgressColumnCell', () => {
    const seats: ProgressColumn & { component: 'ProgressColumn' } = {
        ...base,
        component: 'ProgressColumn',
        label: 'Reserved seats',
    };
    const cell = (value: unknown, record: ResourceRecord = {}, column: Partial<ProgressColumn> = {}) =>
        render(<ColumnCell column={{ ...seats, ...column }} value={value} record={record} />).container;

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

describe('SelectColumnCell', () => {
    afterEach(() => vi.restoreAllMocks());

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
        rerender(cell('approved', served));
        expect(swatch()).toBeNull();
        rerender(cell('approved', { value: { color: 'success' } }));
        expect(swatch()!.style.background).toBe('var(--success)');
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
