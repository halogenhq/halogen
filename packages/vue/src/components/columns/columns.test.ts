// @vitest-environment jsdom
import type {
    Column,
    CustomColumn,
    CustomColumnProps,
    IconColumn,
    ImageColumn,
    ProgressColumn,
    ResourceRecord,
    SparklineColumn,
    TextColumn,
} from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { http } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, shallowReactive, type Component, type DefineComponent, type Slots } from 'vue';
import { ColorColumnCell } from '@/components/columns/color-column';
import { ColumnCell } from '@/components/columns/column-cell';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { SelectColumnCell } from '@/components/columns/select-column';
import { TextColumnCell } from '@/components/columns/text-column';
import TextInputColumnCell from '@/components/columns/text-input-column.vue';
import ToggleColumnCell from '@/components/columns/toggle-column.vue';
import { render } from '@/test/render';

let cleanup = () => {};

// Draws a cell in place of the one before it, and takes the props that a reload brings it.
function show(cell: Component, props: object, slots?: object) {
    cleanup();
    const given = shallowReactive({ ...props });
    const { container, unmount } = render(() => () => h(cell as DefineComponent, { ...given }, slots as Slots));
    cleanup = unmount;
    const reload = (next: object) => {
        Object.assign(given, next);
        return nextTick();
    };
    return { container, reload };
}

const linkTo = (href: string) => ({ link: ({ content }: { content: Component }) => h('a', { href }, h(content)) });

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

function text(column: Partial<TextColumn>, value: unknown, record: ResourceRecord = {}) {
    return show(TextColumnCell, { column: { ...base, ...column }, value, record }).container.textContent;
}

describe('TextColumnCell', () => {
    it('shows the initials of a person before the name, out of its accessible text', () => {
        show(TextColumnCell, { column: { ...base, avatar: true }, value: 'Bao Le', record: {} });
        const avatar = screen.getByText('BL').closest('[data-slot="avatar"]')!;
        expect(avatar.getAttribute('aria-hidden')).toBe('true');
        expect(screen.getByText('Bao Le')).toBeTruthy();
    });

    it('links no phone number inside a link of the cell’s own', async () => {
        const column = { ...base, phone: 'national' as const };
        show(TextColumnCell, { column, value: '+842438260199', record: {} }, linkTo('/venues/1'));
        expect((await screen.findByText('024 3826 0199')).closest('a')?.getAttribute('href')).toBe('/venues/1');
        expect(screen.getAllByRole('link')).toHaveLength(1);
    });

    it("starts an expandable list's button where the list starts", () => {
        text({ list: true, limitList: 1, expandableLimitedList: true }, ['rust', 'react']);
        expect(screen.getByRole('button', { name: 'Show 1 more' }).classList).toContain('px-0');
    });

    it('clamps wrapped text and rich text to their lines, and a line that does not wrap to none', () => {
        const cell = (column: Partial<TextColumn>) => {
            const { container } = show(TextColumnCell, {
                column: { ...base, lineClamp: 2, ...column },
                value: 'A long note',
                record: {},
            });
            const clamped = container.querySelector<HTMLElement>('.line-clamp-\\(--lines\\)');
            return clamped && [clamped.textContent, clamped.style.getPropertyValue('--lines')];
        };
        expect(cell({ wrap: true })).toEqual(['A long note', '2']);
        expect(cell({ html: true })).toEqual(['A long note', '2']);
        expect(cell({})).toBeNull();
    });

    it('takes the tooltip, color, icon and description that the row carries for the cell', async () => {
        const record: ResourceRecord = {
            $cells: {
                value: { tooltip: 'ada@example.com', color: 'danger', icon: 'pin', description: 'Two left' },
            },
        };
        const { container } = show(ColumnCell, {
            column: { ...base, component: 'TextColumn', color: 'gray' } as Column,
            value: 'Ada',
            record,
        });
        const button = screen.getByRole('button', { name: 'Ada' });
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe('ada@example.com');
        expect(button.querySelector('.color-danger')).not.toBeNull();
        await waitFor(() => expect(container.querySelector('.lucide-pin')).not.toBeNull());
        expect(screen.getByText('Two left').parentElement!.classList).toContain('text-muted-foreground');
    });

    it("shows a value's icon in its badge, or before its text in place of the column's", async () => {
        const icons = [{ value: 'review', icon: 'eye' as const }];
        const badge = show(TextColumnCell, {
            column: { ...base, badge: true, icon: 'pin', icons },
            value: 'review',
            record: {},
        });
        await waitFor(() => expect(badge.container.querySelector('[data-halogen-badge] .lucide-eye')).not.toBeNull());
        expect(badge.container.querySelector('.lucide-pin')).toBeNull();
        const plain = show(TextColumnCell, { column: { ...base, icon: 'pin', icons }, value: 'review', record: {} });
        await waitFor(() => expect(plain.container.querySelector('.lucide-eye')).not.toBeNull());
        expect(plain.container.querySelector('.lucide-pin')).toBeNull();
        const other = show(TextColumnCell, { column: { ...base, icon: 'pin', icons }, value: 'draft', record: {} });
        await waitFor(() => expect(other.container.querySelector('.lucide-pin')).not.toBeNull());
        const record: ResourceRecord = { $cells: { value: { icon: 'zap' } } };
        const own = show(TextColumnCell, { column: { ...base, badge: true, icons }, value: 'review', record });
        await waitFor(() => expect(own.container.querySelector('[data-halogen-badge] .lucide-zap')).not.toBeNull());
        expect(own.container.querySelector('.lucide-eye')).toBeNull();
    });

    it('gives each badge of a list the icon of its value', async () => {
        const icons = [{ value: 'rust', icon: 'cog' as const }];
        const { container } = show(TextColumnCell, {
            column: { ...base, badge: true, icons },
            value: ['rust', 'ops'],
            record: {},
        });
        await waitFor(() => expect(container.querySelector('.lucide-cog')).not.toBeNull());
        const badges = [...container.querySelectorAll('[data-halogen-badge]')];
        expect(badges.map((badge) => badge.querySelectorAll('svg').length)).toEqual([1, 0]);
    });

    // P72: beside its label on a card, the value's text sets its baseline, which the icon would set at its bottom edge.
    it('takes its baseline from its text rather than from its icon, and keeps its copy button in their middle', async () => {
        const { container } = show(TextColumnCell, {
            column: { ...base, icon: 'pin', copyable: true },
            value: 'Ada',
            record: {},
        });
        await waitFor(() => expect(container.querySelector('.lucide-pin')).not.toBeNull());
        const icon = container.querySelector('.lucide-pin')!;
        expect(icon.classList).toContain('self-center');
        expect(icon.parentElement!.className.split(' ')).toContain('items-baseline');
        expect(icon.parentElement!.textContent).toBe('Ada');
        const copy = screen.getByRole('button', { name: 'Copy Value' });
        expect(copy.parentElement!.className.split(' ')).toContain('items-center');
    });

    it('shows each item of a badge column as a status badge', () => {
        show(TextColumnCell, {
            column: { ...base, badge: true, colors: [{ value: 'review', color: 'warning' }] },
            value: ['review', 'draft'],
            record: {},
        });
        const review = screen.getByText('review').closest('[data-halogen-badge]');
        expect(review?.getAttribute('data-halogen-color')).toBe('warning');
        expect(screen.getByText('draft').closest('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe(
            'gray',
        );
    });

    it('sets the size, weight and font of the text', () => {
        const { container } = show(TextColumnCell, {
            column: { ...base, size: 'lg', weight: 'bold', fontFamily: 'mono' },
            value: 'slug',
            record: {},
        });
        expect(container.querySelector('.text-lg.font-bold.font-mono')).not.toBeNull();
    });
});

registerHalogenComponent('ReadingTime', () =>
    Promise.resolve({ default: ({ value }: CustomColumnProps<null, number>) => h('span', `${value} min`) }),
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
        const { container } = show(ColumnCell, { column, value: undefined, record: { id: 1 } });
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(container.textContent).toBe('Loading Reading time…');
        show(ColumnCell, { column, value: 7, record: { id: 1, reading_time: 7 } });
        expect(await screen.findByText('7 min')).toBeTruthy();
    });
});

describe('ImageColumnCell', () => {
    const image = (column: Partial<ImageColumn>, value: unknown) =>
        show(ImageColumnCell, { column: { ...base, ...column }, value, record: {} }).container;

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
        show(ColumnCell, { column: { ...views, ...column }, value, record }).container;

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
        show(ColumnCell, { column: { ...seats, ...column }, value, record }).container;

    it('colors the bar by the share of its maximum', () => {
        const thresholds = [{ from: 100, color: 'danger' as const }];
        const color = (value: number, column?: Partial<ProgressColumn>) => {
            cell(value, {}, { maxValue: 80, ...column });
            const bar = screen.getByRole('progressbar').querySelector<HTMLElement>('[data-slot="progress-track"]')!;
            return bar.style.getPropertyValue('--primary');
        };
        expect([color(6), color(80), color(80, { thresholds })]).toEqual([
            'var(--chart-1)',
            'var(--success)',
            'var(--destructive)',
        ]);
    });

    it('shows the description that the row carries under the bar, outside the row’s link', () => {
        show(
            ColumnCell,
            {
                column: { ...seats, maxValue: 80 },
                value: 6,
                record: { $cells: { value: { description: '4 held for sponsors' } } },
            },
            linkTo('/admin/meetups/1'),
        );
        expect(screen.getByRole('link').querySelector('[role="progressbar"]')).not.toBeNull();
        expect(screen.getByText('4 held for sponsors').closest('a')).toBeNull();
    });
});

describe('IconColumnCell', () => {
    const icons = { ...base, icons: [{ value: 'students', icon: 'graduation-cap' as const }] };

    it('shows an icon for each item of a list, at its size', async () => {
        const { container } = show(IconColumnCell, {
            column: { ...icons, size: 'lg', wrap: true },
            value: ['students'],
            record: {},
        });
        expect(
            (await screen.findByRole('img', { name: 'students' })).classList,
            '20 px, as the contract says',
        ).toContain('size-5');
        expect(container.querySelector('.flex-wrap')).not.toBeNull();
        show(IconColumnCell, { column: { ...icons, size: 'md' }, value: 'students', record: {} });
        expect((await screen.findByRole('img', { name: 'students' })).classList, 'md is 18 px').toContain('size-4.5');
        show(IconColumnCell, { column: icons, value: 'students', record: {} });
        expect((await screen.findByRole('img', { name: 'students' })).classList, 'large by default').toContain(
            'size-5',
        );
    });

    it('draws false as a gray cross, and true as a success check, unless the column names their colors', () => {
        const color = (column: Partial<IconColumn>, value: boolean) => {
            show(IconColumnCell, { column: { ...base, boolean: true, ...column }, value, record: {} });
            const classes = [...screen.getByRole('img').classList];
            return classes;
        };
        expect(color({}, false)).toContain('color-gray');
        expect(color({}, false)).not.toContain('color-danger');
        expect(color({}, true)).toContain('color-success');
        expect(color({ falseColor: 'danger' }, false)).toContain('color-danger');
    });

    it('takes the icon, color and tooltip that the row carries for the cell', async () => {
        const record: ResourceRecord = { $cells: { value: { icon: 'eye', color: 'warning', tooltip: 'Half full' } } };
        show(IconColumnCell, { column: icons, value: 'students', record });
        const icon = await screen.findByRole('img', { name: 'students' });
        expect([...icon.classList]).toEqual(expect.arrayContaining(['lucide-eye', 'color-warning']));
        expect(screen.getByRole('tooltip', { hidden: true }).textContent).toBe('Half full');
    });
});

describe('ColorColumnCell', () => {
    it('shows each color as a swatch named by its text, with a copy button', () => {
        const { container } = show(ColorColumnCell, {
            column: { ...base, copyable: true },
            value: '#2563eb',
            record: {},
        });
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
    it('changes nothing without a write', () => {
        show(ToggleColumnCell, { column: base, value: true, record: {} });
        expect(screen.getByRole('switch', { name: 'Value' }).hasAttribute('data-disabled')).toBe(true);
    });
});

describe('TextInputColumnCell', () => {
    it('fills a column that sets a width', () => {
        const { container } = show(TextInputColumnCell, { column: base, value: 'a', record: {}, write: vi.fn() });
        expect(container.firstElementChild!.classList).toContain('group-[:not([data-fluid])]/cell:w-full');
    });

    it('leaves Enter and Escape to an input method that composes', async () => {
        const write = vi.fn();
        show(TextInputColumnCell, { column: base, value: '', record: {}, write });
        const input = screen.getByRole<HTMLInputElement>('textbox', { name: 'Value' });
        await fireEvent.input(input, { target: { value: 'に' } });
        await fireEvent.keyDown(input, { key: 'Enter', isComposing: true });
        await fireEvent.keyDown(input, { key: 'Escape', isComposing: true });
        // Safari's key that ends the composition.
        await fireEvent.keyDown(input, { key: 'Enter', keyCode: 229 });
        expect(input.value).toBe('に');
        expect(write).not.toHaveBeenCalled();
        await fireEvent.keyDown(input, { key: 'Enter', keyCode: 13 });
        expect(write).toHaveBeenCalledWith('に', expect.any(Function));
    });
});

describe('SelectColumnCell', () => {
    afterEach(() => vi.restoreAllMocks());

    it('shows the swatch that the server gave its value, and none for a value chosen since', async () => {
        const options = [
            { value: 'pending', label: 'Pending' },
            { value: 'approved', label: 'Approved' },
        ];
        const served = { value: { color: 'info' as const } };
        const cell = (value: string, $cells: ResourceRecord['$cells']) => ({
            column: { ...base, options },
            value,
            record: { $cells },
            write: vi.fn(),
        });
        const { container, reload } = show(SelectColumnCell, cell('pending', served));
        const swatch = () => container.querySelector<HTMLElement>('[style*="background"]');
        expect(swatch()!.style.background).toBe('var(--info)');
        expect([...swatch()!.parentElement!.classList]).toEqual(expect.arrayContaining(['items-center', 'gap-1.5']));
        await reload(cell('approved', served));
        expect(swatch()).toBeNull();
        await reload(cell('approved', { value: { color: 'success' } }));
        expect(swatch()!.style.background).toBe('var(--success)');
    });

    it('opens its options as wide as they need, with an empty search', async () => {
        const options = [
            { value: 'uncategorized', label: 'Uncategorized' },
            { value: 'news', label: 'News' },
        ];
        show(SelectColumnCell, {
            column: { ...base, options, searchableOptions: true },
            value: 'news',
            record: {},
            write: vi.fn(),
        });
        await fireEvent.click(screen.getByText('News'));
        const search = await screen.findByRole('combobox', { name: 'Search Value' });
        expect((search as HTMLInputElement).value, 'the chosen label stays on the button').toBe('');
        expect(search.getAttribute('placeholder')).toBe('Search…');
        const popup = search.closest('[data-slot="combobox-content"]')!;
        expect([...popup.classList]).toEqual(
            expect.arrayContaining(['w-max', 'min-w-(--anchor-width)', 'max-w-(--available-width)']),
        );
        await fireEvent.update(search, 'unc');
        await fireEvent.keyDown(search, { key: 'Escape' });
        await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Search Value' })).toBeNull());
        await fireEvent.click(screen.getByText('News'));
        const reopened = await screen.findByRole('combobox', { name: 'Search Value' });
        expect((reopened as HTMLInputElement).value, 'a new opening starts a new search').toBe('');
    });

    it('names a related record after a failed write and a reload, though the search left it out', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([{ value: '5', label: 'Go' }]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const write = vi.fn();
        const column = { ...base, relationship: { titleAttribute: 'name' } };
        const cell = (value: string, label: string) => ({
            column,
            value,
            record: { $cells: { value: { label } } },
            write,
            optionsUrl: '/admin/posts/columns/value/options',
        });
        const { reload } = show(SelectColumnCell, cell('3', 'Rust'));
        const trigger = (description: string) => screen.getByRole('button', { name: 'Value', description });
        expect(trigger('Rust').textContent).toContain('Rust');
        await fireEvent.click(trigger('Rust'));
        await fireEvent.click(await screen.findByRole('option', { name: 'Go' }));
        expect(write).toHaveBeenCalledWith('5', expect.any(Function));
        // The write failed, and the row holds its first record again, which the search's results leave out.
        await reload(cell('3', 'Rust'));
        expect(trigger('Rust').textContent).toContain('Rust');
        // A reload renames the record, and another moves the row to a record the cell hasn't shown.
        await reload(cell('3', 'Rust in production'));
        expect(trigger('Rust in production').textContent).toContain('Rust in production');
        await reload(cell('8', 'Zig'));
        expect(trigger('Zig').textContent).toContain('Zig');
    });
});

describe('a cell whose control has not loaded', () => {
    const select = { ...base, component: 'SelectColumn' } as const;
    const edit = { url: '', optionsUrl: '', slug: 'posts', keyName: 'id', key: '1', version: () => undefined };
    const pending = (column: object, value: unknown, record: ResourceRecord = {}) =>
        show(ColumnCell, { column: { ...select, ...column } as Column, value, record, edit }).container.textContent;

    it('shows the label of its choice, whose width the control takes', async () => {
        const options = [{ value: '3', label: 'Company news' }];
        expect(pending({ options }, 3)).toBe('Company news');
        expect(pending({ options, placeholder: 'Uncategorized' }, null)).toBe('Uncategorized');
        await vi.dynamicImportSettled();
    });
});
