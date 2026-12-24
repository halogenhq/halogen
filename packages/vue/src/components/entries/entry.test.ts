// @vitest-environment jsdom
import type { Component as SchemaComponent, EntryComponent, PresentedField, TextEntry } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { http } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, shallowRef, type Component, type Slots } from 'vue';
import { EntryView } from '@/components/entries/entry';
import type { EntrySchema } from '@/components/entries/repeatable-entry';
import FieldValue from '@/components/entries/field-value.vue';
import { page } from '@/test/page';
import { render as mount } from '@/test/render';

let unmount = () => {};
const cleanup = () => unmount();

// Draws what `props` holds, which `rerender` replaces.
function render(component: Component, props: object, slots?: Record<string, (scope: never) => unknown>) {
    const given = shallowRef(props);
    const mounted = mount(() => () => h(component, given.value, slots as Slots));
    unmount = mounted.unmount;
    const rerender = async (next: object) => {
        given.value = next;
        await nextTick();
    };
    return { container: mounted.container, rerender };
}

const entry: EntryComponent = { component: 'TextEntry', name: 'views', label: 'Views' };

function shown(value: unknown, component: EntryComponent = entry) {
    render(EntryView, { component, value });
    return screen.getByRole('group', { name: component.label }).querySelector('p')?.textContent;
}

describe('EntryView', () => {
    it('is the container that its images and colors narrow by, which a copy button beside them would empty', () => {
        const color = { component: 'ColorEntry', name: 'views', label: 'Views', copyable: true } as EntryComponent;
        render(EntryView, { component: color, value: '#0ea5e9' });
        const containers = screen.getByRole('group', { name: 'Views' }).querySelectorAll('[class*="@container"]');
        expect([...containers].map((element) => element.className.split(' ').includes('flex-1'))).toEqual([true]);
    });

    it.each([
        ['a number', 42, '42'],
        ['a boolean', true, 'Yes'],
        ['a list', ['rust', 'react'], 'rust, react'],
        ['an object', { a: 1 }, '{"a":1}'],
    ])('shows %s', (_name, value, expected) => {
        expect(shown(value)).toBe(expected);
    });

    it('clamps text and rich text to their lines, and a list of items to none', () => {
        const clamp = (extra: Partial<TextEntry>, value: unknown) => {
            render(EntryView, { component: { ...entry, lineClamp: 3, ...extra } as EntryComponent, value });
            const group = screen.getByRole('group', { name: 'Views' });
            const lines = group
                .querySelector<HTMLElement>('.line-clamp-\\(--lines\\)')
                ?.style.getPropertyValue('--lines');
            cleanup();
            return lines;
        };
        expect(clamp({}, 'A long note')).toBe('3');
        expect(clamp({ html: true }, '<p>A long note</p>')).toBe('3');
        expect(clamp({ list: true }, ['A long note'])).toBeUndefined();
        expect(clamp({ wrap: false }, 'A long note')).toBeUndefined();
    });

    it('shows an instant in the panel’s zone and locale', () => {
        const value = '2026-12-02T10:30:00Z';
        const expected = new Date(value).toLocaleString(undefined, {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: 'UTC',
        });
        expect(shown(value)).toBe(expected);
    });

    it('fills a bar toward the record’s own maximum, or else the entry’s', async () => {
        const seats: EntryComponent = {
            component: 'ProgressEntry',
            name: 'reserved_seats',
            label: 'Reserved seats',
            maxValue: 100,
        };
        const { rerender } = render(EntryView, {
            component: seats,
            value: 6,
            values: { $maxValues: { reserved_seats: 80 } },
        });
        const read = () => screen.getByRole('progressbar', { name: 'Reserved seats' }).getAttribute('aria-valuetext');
        expect(read()).toBe('6 of 80');
        await rerender({ component: seats, value: 6 });
        expect(read()).toBe('6 of 100');
    });

    it('draws a line of the record’s values, or its placeholder without any', async () => {
        const views: EntryComponent = {
            component: 'SparklineEntry',
            name: 'views',
            label: 'Views',
            placeholder: 'None',
        };
        const { container, rerender } = render(EntryView, { component: views, value: [3, 1, 2] });
        expect(screen.getByRole('img', { name: 'Lowest 1, highest 3, last 2' })).toBeTruthy();
        await rerender({ component: views, value: null });
        expect(container.textContent).toContain('None');
    });

    it('shows its placeholder, or a dash, without a value', () => {
        expect(shown(undefined, { ...entry, placeholder: 'Not saved yet' })).toBe('Not saved yet');
        cleanup();
        expect(shown(null)).toBe('—');
    });

    it('has no control', () => {
        render(EntryView, { component: { ...entry, helperText: 'Since launch.' }, value: 1 });
        expect(screen.queryByRole('textbox')).toBeNull();
        expect(screen.getByText('Since launch.')).toBeTruthy();
    });

    it('describes its value with its tooltip, on a button or on its link', () => {
        const component = { ...entry, tooltip: 'Since launch' };
        render(EntryView, { component, value: 42 });
        const button = screen.getByRole('button', { name: '42' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(button.getAttribute('aria-describedby'));
        cleanup();
        render(EntryView, { component, value: 42, url: 'https://example.com/views' });
        const link = screen.getByRole('link', { name: '42' });
        expect(screen.getByRole('tooltip', { hidden: true }).id).toBe(link.getAttribute('aria-describedby'));
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('links its value to its URL, in a new tab when it asks', () => {
        render(EntryView, { component: entry, value: 42, url: 'https://example.com/views' });
        const link = screen.getByRole('link', { name: '42' });
        expect(link.getAttribute('href')).toBe('https://example.com/views');
        expect(link.getAttribute('target')).toBeNull();
        cleanup();
        render(EntryView, { component: { ...entry, openUrlInNewTab: true }, value: 42, url: '/views' });
        expect(screen.getByRole('link', { name: '42' }).getAttribute('target')).toBe('_blank');
    });

    it('keeps a hidden label for screen readers, and lays an inline one beside the value', () => {
        render(EntryView, { component: { ...entry, hiddenLabel: true, alignment: 'end' }, value: 42 });
        const group = screen.getByRole('group', { name: 'Views' });
        expect(screen.getByText('Views').className).toContain('sr-only');
        expect(group.querySelector('.text-end')?.querySelector('p')?.textContent).toBe('42');
        cleanup();
        render(EntryView, { component: { ...entry, inlineLabel: true }, value: 42 });
        const inline = screen.getByRole('group', { name: 'Views' });
        expect(inline.dataset.orientation).toBe('horizontal');
        // The label keeps its column beside a long value, level with its first line.
        expect(inline.className).toContain('items-start');
        expect(inline.className).not.toContain('items-center');
        expect(screen.getByText('Views').className).toContain('flex-none!');
    });

    it('formats its value as a text column does', () => {
        const status: TextEntry = {
            ...entry,
            badge: true,
            labels: [{ value: 'review', label: 'In review' }],
            colors: [{ value: 'review', color: 'warning' }],
        };
        render(EntryView, { component: { component: 'TextEntry', ...status }, value: 'review' });
        expect(screen.getByText('In review').closest('[data-halogen-badge]')?.className).toContain('color-warning');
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

    it("shows a value's icon in its badge, or before its text in place of the entry's", async () => {
        const icons = [{ value: 'review', icon: 'eye' as const }];
        const view = (props: Partial<TextEntry>, value = 'review') => ({
            component: { ...entry, component: 'TextEntry', icons, icon: 'circle', ...props },
            value,
        });
        const { container, rerender } = render(EntryView, view({ badge: true }));
        await waitFor(() => expect(container.querySelector('[data-halogen-badge] .lucide-eye')).not.toBeNull());
        expect(container.querySelectorAll('svg')).toHaveLength(1);
        await rerender(view({}));
        await waitFor(() =>
            expect(container.querySelector('p')?.previousElementSibling?.matches('.lucide-eye')).toBe(true),
        );
        await rerender(view({}, 'draft'));
        await waitFor(() => expect(container.querySelector('.lucide-circle')).not.toBeNull());
    });

    it('shows a list as a line, one item per line, or bullet points, up to its limit', () => {
        expect(shown(['rust', 'react', 'inertia'], { ...entry, limitList: 2 })).toBe('rust, react and 1 more');
        cleanup();
        render(EntryView, { component: { ...entry, bulleted: true }, value: ['rust', 'react'] });
        expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual(['rust', 'react']);
        cleanup();
        expect(shown([], { ...entry, placeholder: 'No tags' })).toBe('No tags');
    });

    it('copies its value with a button beside its link', () => {
        render(EntryView, { component: { ...entry, copyable: true }, value: 42, url: '/views' });
        const button = screen.getByRole('button', { name: 'Copy Views' });
        expect(screen.getByRole('link', { name: '42' }).contains(button)).toBe(false);
    });

    // U10: a View page's boolean says yes or no beside its icon, which a reader sees as well as hears.
    it('shows a boolean as an icon beside its yes or no', () => {
        render(EntryView, {
            component: { component: 'IconEntry', name: 'published', label: 'Published', boolean: true },
            value: true,
        });
        expect(screen.getByText('Yes')).toBeTruthy();
        expect(screen.queryByRole('img', { name: 'Yes' })).toBeNull();
        cleanup();
        render(EntryView, {
            component: {
                component: 'IconEntry',
                name: 'published',
                label: 'Published',
                boolean: true,
                iconOnly: true,
            },
            value: false,
        });
        expect(screen.getByRole('img', { name: 'No' })).toBeTruthy();
    });

    it('draws the icon that its value names when it maps no icons', async () => {
        render(EntryView, {
            component: { component: 'IconEntry', name: 'icon', label: 'Icon' },
            value: 'graduation-cap',
        });
        expect(await screen.findByRole('img', { name: 'Graduation cap' })).toBeTruthy();
    });

    it('shows the placeholder for each blank item of a list of icons', async () => {
        const icons = { component: 'IconEntry', name: 'icons', label: 'Icons', placeholder: 'No icon' } as const;
        render(EntryView, { component: icons, value: ['graduation-cap', null] });
        expect(await screen.findByRole('img', { name: 'Graduation cap' })).toBeTruthy();
        expect(screen.getByText('No icon')).toBeTruthy();
    });

    it('shows a map as a table of keys and values', () => {
        render(EntryView, {
            component: { component: 'KeyValueEntry', name: 'meta', label: 'Meta', keyLabel: 'Setting' },
            value: { theme: 'dark', size: null },
        });
        expect(screen.getByRole('columnheader', { name: 'Setting' })).toBeTruthy();
        expect(screen.getByRole('columnheader', { name: 'Value' })).toBeTruthy();
        expect(screen.getAllByRole('row').map((row) => row.textContent)).toEqual([
            'SettingValue',
            'themedark',
            'size—',
        ]);
        // A box that scrolled sideways would hold nothing that takes the focus.
        for (const cell of screen.getAllByRole('cell')) expect(cell.className).toContain('wrap-anywhere');
        cleanup();
        render(EntryView, {
            component: { component: 'KeyValueEntry', name: 'details', label: 'Details' },
            value: [
                ['door', '2468#'],
                ['wifi', 'forge-guest'],
            ],
        });
        expect(
            screen.getAllByRole('row').map((row) => row.textContent),
            'a list in its order',
        ).toEqual(['KeyValue', 'door2468#', 'wififorge-guest']);
    });

    it('shows an image, described by its alt, or its placeholder', () => {
        const cover = { component: 'ImageEntry', name: 'cover', label: 'Cover', alt: 'The cover' } as const;
        render(EntryView, { component: cover, value: 'https://example.com/cover.png' });
        const image = screen.getByRole('img', { name: 'The cover' });
        expect(image.getAttribute('src')).toBe('https://example.com/cover.png');
        expect((image as HTMLImageElement).style.height).toBe('128px');
        cleanup();
        render(EntryView, { component: { ...cover, placeholder: 'No cover' }, value: null });
        expect(screen.getByText('No cover')).toBeTruthy();
    });
});

describe('an entry’s presentation', () => {
    it('keeps its value in the foreground under a small muted label', () => {
        render(EntryView, { component: entry, value: 42 });
        expect(screen.getByText('Views').className).toContain('text-muted-foreground');
        expect(screen.getByText('42').closest('.text-foreground')).not.toBeNull();
    });

    it('offers the rest of a list that it cuts', async () => {
        render(EntryView, {
            component: { ...entry, limitList: 1, expandableLimitedList: true },
            value: ['a', 'b', 'c'],
        });
        const more = screen.getByRole('button', { name: 'Show 2 more' });
        expect(more.getAttribute('aria-expanded')).toBe('false');
        await fireEvent.click(more);
        expect(screen.getByRole('button', { name: 'Show less' })).toBeTruthy();
    });

    it('follows its value with its suffix action as the record offers it', () => {
        const action = { name: 'publish', label: 'Publish', requiresConfirmation: false };
        const component = { ...entry, suffixAction: { action, state: {} } };
        const suffixAction = ({ action }: { action: { label: string } }) => h('button', action.label);
        render(EntryView, { component, value: 42 }, { suffixAction });
        expect(screen.getByRole('button', { name: 'Publish' })).toBeTruthy();
        cleanup();
        render(EntryView, { component: { ...entry, suffixAction: { action } }, value: 42 }, { suffixAction });
        expect(screen.queryByRole('button', { name: 'Publish' })).toBeNull();
    });

    it('draws its items as rows between hairlines inside a card, under hairlines in a grid there, and as cards outside one', () => {
        const comments = {
            component: 'RepeatableEntry',
            name: 'comments',
            label: 'Comments',
            columns: {},
            children: [{ component: 'TextEntry', name: 'body', label: 'Body' }],
        } as unknown as EntryComponent;
        const value = [
            { values: { body: 'First!' }, urls: {} },
            { values: { body: 'Second' }, urls: {} },
        ];
        const items = (component: EntryComponent, nested?: boolean) => {
            render(
                EntryView,
                { component, value, nested },
                { schema: ({ states }: EntrySchema) => h('span', String(states.values.body)) },
            );
            const shown = ['First!', 'Second'].map((body) => screen.getByText(body).parentElement!);
            cleanup();
            return shown[0].className.split(' ');
        };
        const card = 'rounded-lg';
        expect(items(comments, true)).toContain('border-b');
        expect(items(comments, true)).not.toContain(card);
        // In a grid inside a card, each item sits under a hairline, so that one never runs into the next.
        const grid = { ...comments, grid: { default: 2 } } as EntryComponent;
        expect(items(grid, true)).toContain('border-t');
        expect(items(grid, true)).not.toContain(card);
        expect(items(comments)).toEqual(expect.arrayContaining([card, 'border']));
        for (const plain of [comments, grid]) {
            expect(items({ ...plain, contained: false } as EntryComponent, true).join(' ')).not.toMatch(/\bborder/);
        }
    });

    it('aligns a table column’s cells as its header', () => {
        const talks = {
            component: 'RepeatableEntry',
            name: 'talks',
            label: 'Talks',
            columns: {},
            grid: {},
            children: [{ component: 'TextEntry', name: 'minutes', label: 'Minutes' }],
            table: [{ label: 'Minutes', alignment: 'end' }],
        } as unknown as EntryComponent;
        const rendered: SchemaComponent[] = [];
        render(
            EntryView,
            { component: talks, value: [{ values: { minutes: 45 }, urls: {} }] },
            {
                schema: ({ components }: EntrySchema) => {
                    rendered.push(...components);
                    return null;
                },
            },
        );
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});

describe('a field on a View page without an infolist', () => {
    it('shows the label of the option it chose, or a dash, with no control', () => {
        const status = {
            component: 'Select',
            name: 'status',
            label: 'Status',
            required: false,
            placeholder: 'Pick one',
            helperText: 'Where the post is.',
            options: [{ value: 'review', label: 'In review' }],
        } as PresentedField;
        render(FieldValue, { component: status, value: 'review' });
        expect(screen.getByText('In review')).toBeTruthy();
        expect(screen.queryByRole('combobox')).toBeNull();
        expect(screen.queryByText('Where the post is.')).toBeNull();
        cleanup();
        render(FieldValue, { component: status, value: null });
        expect(screen.getByText('—')).toBeTruthy();
        expect(screen.queryByText('Pick one')).toBeNull();
    });

    it("shows a code by its name, one that the select doesn't offer included", () => {
        const countries = {
            component: 'Select',
            name: 'countries',
            label: 'Countries',
            required: false,
            multiple: true,
            optionsSource: { kind: 'country', codes: ['VN'] },
        } as PresentedField;
        render(FieldValue, { component: countries, value: ['VN', 'SG'] });
        expect(screen.getByText('Vietnam')).toBeTruthy();
        expect(screen.getByText('Singapore')).toBeTruthy();
        cleanup();
        const languages = { ...countries, optionsSource: { kind: 'language', codes: ['ak', 'tw'] } } as PresentedField;
        render(FieldValue, { component: languages, value: ['tw'] });
        expect(screen.getByText('Akan (tw)')).toBeTruthy();
    });

    it.each([
        ['Hi', 'Hi'],
        ['\u0085', '\u2014'],
        ['\ufeff', '\ufeff'],
    ])('shows %j as read-only text', (value, shown) => {
        render(FieldValue, {
            component: { component: 'TextInput', name: 'title', label: 'Title', required: true },
            value,
        });
        const text = screen.getByRole('textbox', { name: 'Title' });
        expect([text.textContent, text.getAttribute('aria-readonly')]).toEqual([shown, 'true']);
        // The label sits as far above its value as an entry's does above its own (UX-079).
        expect(text.parentElement?.className).toContain('gap-2');
    });

    it.each([
        ['min', '13\u00a0min'],
        ['%', '13%'],
    ])('sets a number apart from a suffix in words: %s', (suffix, shown) => {
        const component = { component: 'TextInput', name: 'time', label: 'Time', required: false, suffix } as const;
        render(FieldValue, { component, value: 13 });
        expect(screen.getByRole('textbox', { name: 'Time' }).textContent).toBe(shown);
    });

    it('shows a time of day as a column does', () => {
        const component = { component: 'TimePicker', name: 'starts_at', label: 'Starts at', required: false } as const;
        render(FieldValue, { component: component as PresentedField, value: '18:00:00' });
        expect(screen.getByRole('group', { name: 'Starts at' }).textContent).toMatch(/6:00\sPM/);
    });

    it('renders Markdown, sanitized', async () => {
        render(FieldValue, {
            component: {
                component: 'MarkdownEditor',
                name: 'body',
                label: 'Body',
                required: false,
                toolbarButtons: [],
            },
            value: '**Bold**<script>alert(1)</script>',
        });
        expect((await screen.findByText('Bold')).tagName).toBe('STRONG');
        expect(document.querySelector('script')).toBeNull();
    });

    it('shows a rich editor’s custom block as the server previews it', async () => {
        const request = vi.fn(async () => ({
            status: 200,
            data: '{"config":{"meetup_id":12},"preview":"<h3>Rust night</h3>"}',
            headers: {},
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        render(FieldValue, {
            component: {
                component: 'RichEditor',
                name: 'content',
                label: 'Content',
                required: false,
                toolbarButtons: [],
                fileAttachmentsAcceptedFileTypes: [],
                customBlocks: [{ id: 'meetup-card', label: 'Meetup card' }],
            },
            resourceUrl: '/admin/posts',
            value: '<p>Hi</p><div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:12}"></div>',
        });
        expect(await screen.findByRole('heading', { name: 'Rust night' })).toBeTruthy();
        expect(screen.getByText('Hi')).toBeTruthy();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ url: '/admin/posts/fields/content/blocks/meetup-card/preview' }),
        );
    });
});

describe('a date and time entry in the panel’s zone', () => {
    const browser = process.env.TZ;

    afterEach(() => {
        if (browser === undefined) delete process.env.TZ;
        else process.env.TZ = browser;
        Object.assign(page.props.panel!, { timezone: 'UTC' });
    });

    // The panel runs on Hanoi time, seven hours ahead of UTC, in browsers of other zones.
    it.each(['UTC', 'America/New_York', 'Asia/Tokyo'])('keeps a wall time’s clock in a %s browser', (zone) => {
        process.env.TZ = zone;
        Object.assign(page.props.panel!, { timezone: 'Asia/Ho_Chi_Minh' });
        const expected = new Date('2026-03-04T09:30:00Z').toLocaleString(undefined, {
            dateStyle: 'medium',
            timeStyle: 'short',
            timeZone: 'UTC',
        });
        expect(shown('2026-03-04T09:30:00', { ...entry, format: 'dateTime' })).toBe(expected);
    });
});
