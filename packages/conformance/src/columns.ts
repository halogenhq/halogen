import type { FileDetails, Resource, ResourceRecord } from '@halogenhq/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    announced,
    blur,
    click,
    described,
    find,
    get,
    inVietnamese,
    press,
    recordVisits,
    said,
    sayVietnamese,
    server,
    stage,
    tabTo,
    type,
} from './harness';
import { posts, row } from './posts';
import type { Mount } from './scene';

const statuses = [
    { value: 'pending', label: 'Pending' },
    { value: 'approved', label: 'Approved' },
];

const photo = (name: string): FileDetails => ({ name, type: 'image/png', viewer: 'image', url: `/${name}` });

export type ColumnsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for what each kind of column shows of a value and how a cell changes it, in a list of one
// record. The suite fails as `runCorpus` does, on a console error or an axe violation.
export function runColumns({ mount }: ColumnsOptions): void {
    describe('a column', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { requests, answers } = server();
        const writes = () => visits.map(({ method, path, data }) => [method, path, (data as { value: unknown }).value]);

        afterEach(() => localStorage.clear());

        // The cell that `column` shows of `value`, in place of the list before it.
        const cell = async (
            column: object,
            value?: unknown,
            record: Partial<ResourceRecord> = {},
            page: Record<string, unknown> = {},
        ) => {
            await scene.clear();
            const shown = { component: 'TextColumn', name: 'value', label: 'Value', ...column };
            const columns = [
                posts.table.columns[0],
                { sortable: false, searchable: false, toggleable: false, ...shown },
            ];
            await scene.show({
                resourcePage: 'index',
                resource: { ...posts, table: { ...posts.table, columns } } as Resource,
                records: [
                    {
                        id: 1,
                        title: 'Rust in production',
                        ...(value === undefined ? {} : { value }),
                        ...record,
                    } as ResourceRecord,
                ],
                headerActions: [],
                props: { page },
            });
            return within(await row('Rust in production')).getAllByRole('cell')[1];
        };
        const shows = async (...shown: Parameters<typeof cell>) => said(await cell(...shown));
        // What the tooltip of the value `name` says, as the keyboard reaches it.
        const tip = async (name: string | RegExp) => {
            await tabTo(await get('button', name));
            return said(await get('tooltip'));
        };

        // The whole that a text shows a part of, which its tooltip says under a mouse and a reader reads in its place.
        const whole = async (part: string | RegExp) => {
            const text = await screen.findByText(part);
            const shown = text.closest('[aria-describedby], [aria-labelledby]')!;
            return described(shown) || said(document.getElementById(shown.getAttribute('aria-labelledby') ?? ''));
        };

        describe('of text', () => {
            it('formats money in its currency between its affixes, and words a boolean and a labelled value', async () => {
                const amount = new Intl.NumberFormat('en', { style: 'currency', currency: 'EUR' }).format(12.5);
                expect(await shows({ numeric: { currency: 'EUR' }, prefix: '~', suffix: ' net' }, 12.5)).toBe(
                    `~${amount} net`,
                );
                const labels = [{ value: 'review', label: 'In review' }];
                expect(await shows({ labels }, 'review')).toBe('In review');
                expect(await shows({ labels }, 'draft')).toBe('draft');
                expect(await shows({}, true)).toBe('Yes');
                expect(await shows({}, false)).toBe('No');
                expect(await shows({ labels: [{ value: true, label: 'Has an agenda' }] }, true)).toBe('Has an agenda');
            });

            it("shows an amount in its record's own currency, with that currency's decimals", async () => {
                const money = { numeric: { currency: 'EUR' } };
                const inCurrency = (currency: string) => ({ $cells: { value: { currency } } }) as object;
                expect(await shows(money, 1500, inCurrency('JPY'))).toBe('¥1,500');
                expect(await shows(money, 1500, inCurrency('USD'))).toBe('$1,500.00');
                expect(await shows(money, 1500)).toBe('€1,500.00');
            });

            it('shows the default, or else the placeholder, without a value', async () => {
                const labels = [{ value: 'draft', label: 'Draft' }];
                expect(await shows({ default: 'draft', labels }, null)).toBe('Draft');
                expect(await shows({ placeholder: 'Not set' }, '')).toBe('Not set');
                expect(await shows({})).toBe('—Empty');
                await scene.audit();
            });

            it("shows a person's initials that no reader hears, and each badge in its value's colour", async () => {
                await cell({ avatar: true }, 'Bao Le');
                expect((await screen.findByText('BL')).closest('[aria-hidden="true"]')).not.toBeNull();
                const colors = [{ value: 'review', color: 'warning' }];
                const shown = within(await cell({ badge: true, colors }, ['review', 'draft']));
                const color = (text: string) =>
                    shown.getByText(text).closest<HTMLElement>('[data-halogen-badge]')!.dataset.halogenColor;
                expect([color('review'), color('draft')]).toEqual(['warning', 'gray']);
            });

            it("holds its place until a lazy column's value loads", async () => {
                expect(await shows({ lazy: true })).toBe('Loading Value…');
                expect(await shows({ lazy: true }, 1280)).toBe('1280');
            });

            it('links a phone number, and shows any other text as it is', async () => {
                await cell({ phone: 'international' }, '+842438260199');
                const link = await get('link', '+84 24 3826 0199');
                expect(link.getAttribute('href')).toBe('tel:+842438260199');
                await cell({ phone: 'national' }, '+842438260199');
                await get('link', '024 3826 0199');
                const plain = await cell({ phone: 'international' }, 'ask at the desk');
                await vi.dynamicImportSettled();
                expect(said(plain)).toBe('ask at the desk');
                expect(within(plain).queryByRole('link')).toBeNull();
                const elsewhere = { $cells: { value: { url: '/venues/1' } } } as object;
                const linked = await cell({ phone: 'national' }, '+842438260199', elsewhere);
                await within(linked).findByText('024 3826 0199');
                const links = within(linked).getAllByRole('link');
                expect(
                    links.map((one) => one.getAttribute('href')),
                    "in the cell's own link",
                ).toEqual(['/venues/1']);
            });

            it('lists items in a line or as bullet points, and offers those past its limit', async () => {
                const tags = ['rust', 'ops', 'async'];
                expect(await shows({}, tags.slice(0, 2))).toBe('rust, ops');
                expect(await shows({ limitList: 2 }, tags)).toBe('rust, ops and 1 more');
                const items = within(await cell({ separator: ',', bulleted: true }, 'rust, ops')).getAllByRole(
                    'listitem',
                );
                expect(items.map(said)).toEqual(['rust', 'ops']);
                const cut = await cell({ limitList: 1, expandableLimitedList: true }, tags);
                await click(await get('button', 'Show 2 more'));
                expect(said(cut)).toContain('rust, ops, async');
                await click(await get('button', 'Show less'));
                expect((await get('button', 'Show 2 more')).getAttribute('aria-expanded')).toBe('false');
            });

            it('says the rest of its value in a tooltip: its own, the words it cuts and the date of a moment', async () => {
                await cell({ tooltip: 'Counted from the content' }, '5 min');
                expect(await tip('5 min')).toBe('Counted from the content');
                await cell({ words: 3 }, 'What a year of Rust');
                expect(await whole('What a year…')).toBe('What a year of Rust');
                const at = new Date(Date.now() - 3 * 24 * 60 * 60 * 1000).toISOString();
                const zone = 'America/New_York';
                await cell({ format: 'since', dateTooltip: 'dateTime', timezone: zone }, at);
                const style = { dateStyle: 'medium', timeStyle: 'short', timeZone: zone } as const;
                expect(await whole('3 days ago')).toBe(
                    new Date(at).toLocaleString('en', style).replaceAll(/\s+/g, ' '),
                );
            });

            it("shows the record's description, and what the row carries for the cell", async () => {
                expect(await shows({ description: 'slug' }, 'Hello', { slug: 'hello' })).toBe('Hellohello');
                const own = { tooltip: 'ada@example.com', color: 'danger', description: 'Two left' };
                const shown = await cell({}, 'Ada', { $cells: { value: own } } as object);
                expect(said(shown)).toContain('Two left');
                expect(await tip('Ada')).toBe('ada@example.com');
            });

            it("shows a value's icon in place of the column's own, and the row's in place of both", async () => {
                const icons = [{ value: 'review', icon: 'eye' }];
                const icon = async (column: object, value: unknown, record: object = {}) => {
                    const shown = await cell({ icon: 'circle', icons, ...column }, value, record);
                    await waitFor(() => expect(shown.querySelectorAll('svg')).toHaveLength(1));
                    return shown.querySelector('svg')!.innerHTML;
                };
                const own = await icon({}, 'draft');
                const eye = await icon({}, 'review');
                expect(eye).not.toBe(own);
                expect(await icon({ badge: true }, 'review')).toBe(eye);
                expect(await icon({ badge: true, icon: undefined }, ['review', 'draft']), 'one badge has none').toBe(
                    eye,
                );
                const carried = await icon({}, 'review', { $cells: { value: { icon: 'zap' } } });
                expect([own, eye]).not.toContain(carried);
            });

            it('copies its value', async () => {
                await cell({ copyable: true }, 'Ada');
                await get('button', 'Copy Value');
                await cell({ component: 'ColorColumn', copyable: true }, '#2563eb');
                await get('button', 'Copy Value');
                await scene.audit();
            });

            it.each(['UTC', 'America/New_York', 'Asia/Tokyo'])(
                "keeps a wall time's clock in a %s browser, and shows an instant in the panel's zone",
                async (zone) => {
                    vi.stubEnv('TZ', zone);
                    const page = { panel: { timezone: 'Asia/Ho_Chi_Minh' } };
                    const at = (timeZone: string) =>
                        new Date('2026-03-04T09:30:00Z')
                            .toLocaleString('en', { dateStyle: 'medium', timeStyle: 'short', timeZone })
                            .replaceAll(/\s+/g, ' ');
                    try {
                        expect(await shows({ format: 'dateTime' }, '2026-03-04T09:30:00', {}, page)).toBe(at('UTC'));
                        expect(await shows({ format: 'dateTime' }, '2026-03-04T09:30:00Z', {}, page)).toBe(
                            at('Asia/Ho_Chi_Minh'),
                        );
                        expect(await shows({ format: 'time' }, '18:30:00', {}, page)).toBe('6:30 PM');
                        const long = { format: 'time', timeStyle: 'medium' };
                        expect(await shows(long, '18:30:00', {}, page)).toBe('6:30:00 PM');
                    } finally {
                        vi.unstubAllEnvs();
                    }
                },
            );
        });

        describe('of images', () => {
            const images = { component: 'ImageColumn' };
            const sources = (shown: HTMLElement) =>
                [...shown.querySelectorAll('img')].map((image) => image.getAttribute('src'));

            it('describes each image, and says when a record has none', async () => {
                await cell({ ...images, alt: 'Cover' }, '/cover.png');
                await get('img', 'Cover');
                const decorative = await cell({ ...images, decorative: true }, '/cover.png');
                expect(decorative.querySelector('img')?.getAttribute('alt')).toBe('');
                const none = await cell({ ...images, alt: 'Cover' }, null);
                expect([sources(none), said(none)]).toEqual([[], 'No image']);
                expect(await shows({ ...images, alt: 'Cover' }, [])).toBe('—Empty');
                expect(sources(await cell({ ...images, alt: 'Cover', defaultUrl: '/none.png' }, null))).toEqual([
                    '/none.png',
                ]);
                const stacked = { ...images, alt: 'Member', stacked: true, limit: 2 };
                const team = await cell(stacked, ['/a.png', '/b.png', '/c.png']);
                expect([sources(team), said(team)]).toEqual([['/a.png', '/b.png'], 'and 1 more']);
            });

            it('describes each image by its own name, and shows an icon for one without a picture', async () => {
                const photos = { ...images, square: true, limit: 2 };
                const named = [{ name: 'Main hall', url: '/hall.png' }, { name: 'floor-plan.pdf' }, { name: 'Stage' }];
                const shown = await cell(photos, named);
                await get('img', 'Main hall');
                expect(sources(shown)).toEqual(['/hall.png']);
                expect(said(shown)).toMatch(/^floor-plan\.pdf ?and 1 more$/);
                const decorative = await cell({ ...photos, decorative: true }, named);
                expect([within(decorative).queryByRole('img'), said(decorative)]).toEqual([null, 'and 1 more']);
                expect(await shows({ ...photos, lazy: true })).toBe('Loading Value…');
            });

            it('opens the images that the server checked, those past its limit too', async () => {
                const hall = { ...images, alt: 'Hall', openable: true };
                const shown = await cell({ ...hall, limit: 2 }, [photo('a.png'), '/plan.svg', photo('b.png')]);
                expect(sources(shown)).toEqual(['/a.png', '/plan.svg']);
                expect(within(shown).getAllByRole('button')).toHaveLength(1);
                await click(await get('button', 'Open Hall, 1 of 2'));
                await click(await get('button', 'Next file'));
                await get('dialog', 'b.png');
                await cell({ ...hall, stacked: true }, [photo('a.png'), photo('b.png')]);
                await click(await get('button', 'Open Hall, 1 of 2'));
                await get('dialog', 'a.png');
            });
        });

        describe('of icons', () => {
            const icons = { component: 'IconColumn', icons: [{ value: 'students', icon: 'graduation-cap' }] };

            it('names each icon by its value, or by itself where the column maps none', async () => {
                await cell(icons, ['students']);
                await get('img', 'students');
                await cell({ component: 'IconColumn' }, 'graduation-cap');
                await get('img', 'Graduation cap');
                const unmapped = await cell(icons, 'graduation-cap');
                expect(within(unmapped).queryByRole('img')).toBeNull();
                const unknown = await cell({ component: 'IconColumn' }, 'no-such-icon');
                await within(unknown).findByText('—');
            });

            it('says what the row carries for the cell in its tooltip', async () => {
                const own = { icon: 'eye', color: 'warning', tooltip: 'Half full' };
                const shown = await cell(icons, 'students', { $cells: { value: own } } as object);
                await get('img', 'students');
                await tabTo(within(shown).getByRole('button'));
                expect(said(await get('tooltip'))).toBe('Half full');
            });
        });

        describe('of figures', () => {
            it('reads a line as its lowest, its highest and its last value', async () => {
                const views = { component: 'SparklineColumn', placeholder: 'No views' };
                await cell(views, [2, 1200, 5]);
                await get('img', 'Lowest 2, highest 1,200, last 5');
                await cell(views, [7]);
                await get('img', 'Lowest 7, highest 7, last 7');
                expect(await shows(views, [])).toBe('No views');
            });

            it("fills a bar toward the record's own maximum, or else the column's", async () => {
                const seats = { component: 'ProgressColumn', label: 'Reserved seats', placeholder: 'Not started' };
                const read = async (value: unknown, maxValue?: number, own?: number) => {
                    const record = own === undefined ? {} : { $maxValues: { value: own } };
                    const shown = await cell({ ...seats, maxValue }, value, record as object);
                    const bar = within(shown).queryByRole('progressbar', { name: 'Reserved seats' });
                    const [now, max, text] = ['now', 'max', 'text'].map((at) => bar?.getAttribute(`aria-value${at}`));
                    if (bar) expect(text).toBe(said(shown));
                    return [said(shown), now, max];
                };
                expect(await read(6, 100, 80)).toEqual(['6 of 80', '6', '80']);
                expect(await read(96, 80), 'the bar stops at its maximum').toEqual(['96 of 80', '80', '80']);
                expect(await read(-4, 80)).toEqual(['-4 of 80', '0', '80']);
                expect(await read(6, undefined, 0)).toEqual(['6', undefined, undefined]);
                expect(await read(6)).toEqual(['6', undefined, undefined]);
                expect(await read(null, 80)).toEqual(['Not started', undefined, undefined]);
                const own = { url: '/admin/meetups/1', description: '4 held for sponsors' };
                await cell({ ...seats, maxValue: 80 }, 6, { $cells: { value: own } } as object);
                const link = (await get('progressbar', 'Reserved seats')).closest('a')!;
                expect(link.getAttribute('href')).toBe('/admin/meetups/1');
                expect(link.contains(screen.getByText('4 held for sponsors'))).toBe(false);
            });

            it('shows a color by its text, beside a swatch of it', async () => {
                const shown = await cell({ component: 'ColorColumn' }, '#2563eb');
                expect(said(shown)).toBe('#2563eb');
                const swatch = shown.querySelector<HTMLElement>('[aria-hidden="true"]')!;
                expect(swatch.style.backgroundColor).toBe('rgb(37, 99, 235)');
            });
        });

        describe('that the user edits', () => {
            it('writes a flipped toggle and a checked checkbox, and says why the server refused one', async () => {
                await cell({ component: 'ToggleColumn' }, false);
                await click(await get('switch', 'Value'));
                expect(writes()).toEqual([['patch', '/admin/posts/1/columns/value', true]]);
                await visits[0].options.onError?.({ value: 'The value is invalid.' }, {} as never);
                await find({ text: 'The value is invalid.' });
                await cell({ component: 'CheckboxColumn' }, false);
                await click(await get('checkbox', 'Value'));
                expect(writes()).toHaveLength(2);
                expect(writes()[1]).toEqual(['patch', '/admin/posts/1/columns/value', true]);
            });

            it('writes a changed number on Enter or as the focus leaves, and puts it back on Escape', async () => {
                await cell({ component: 'TextInputColumn', type: 'number', nullable: true }, 5);
                const input = await get<HTMLInputElement>('spinbutton', 'Value');
                const written = () => writes().at(-1)?.[2];
                await press(input, 'Enter');
                expect(writes()).toEqual([]);
                await type(input, '7.5');
                await press(input, 'Enter');
                expect(written()).toBe(7.5);
                await type(input, '9007199254740993');
                await press(input, 'Enter');
                expect(written(), 'a number past what the browser holds').toBe('9007199254740993');
                await type(input, '');
                await blur(input);
                expect(written()).toBeNull();
                await type(input, '9');
                await press(input, 'Escape');
                expect(input.value).toBe('5');
                expect(writes()).toHaveLength(3);
            });

            it('sends a number that it cannot read as it is typed, for the server to refuse', async () => {
                await cell({ component: 'TextInputColumn', type: 'number', nullable: true }, 5);
                const input = await get<HTMLInputElement>('spinbutton', 'Value');
                for (const text of ['12a', '1.500.000']) {
                    await type(input, text);
                    await press(input, 'Enter');
                    expect([input.value, writes().at(-1)?.[2]]).toEqual([text, text]);
                }
                await visits.at(-1)!.options.onError?.({ value: 'The value field must be a number.' }, {} as never);
                await find({ text: 'The value field must be a number.' });
            });

            it("reads, shows and steps a number in the page's formatting locale", async () => {
                const column = { component: 'TextInputColumn', type: 'number', step: 0.5 };
                await cell(column, 7.5, {}, inVietnamese);
                const input = await get<HTMLInputElement>('spinbutton', 'Value');
                expect([input.value, input.getAttribute('aria-valuenow')]).toEqual(['7,5', '7.5']);
                await type(input, '1,5');
                await press(input, 'Enter');
                expect(writes().at(-1)?.[2]).toBe(1.5);
                await press(input, 'ArrowUp');
                expect([input.value, input.getAttribute('aria-valuenow')]).toEqual(['2', '2']);
                await press(input, 'Enter');
                expect(writes().at(-1)?.[2]).toBe(2);
            });

            it('leaves Enter and Escape to an input method that composes', async () => {
                await cell({ component: 'TextInputColumn' }, '');
                const input = await get<HTMLInputElement>('textbox', 'Value');
                await type(input, 'に');
                fireEvent.keyDown(input, { key: 'Enter', isComposing: true });
                fireEvent.keyDown(input, { key: 'Escape', isComposing: true });
                // Safari's key that ends the composition.
                fireEvent.keyDown(input, { key: 'Enter', keyCode: 229 });
                expect([input.value, writes()]).toEqual(['に', []]);
                await press(input, 'Enter');
                expect(writes()).toEqual([['patch', '/admin/posts/1/columns/value', 'に']]);
            });

            it('reads as the label of its choice, with no control, where the user may not change it', async () => {
                for (const searchableOptions of [false, true]) {
                    const select = { component: 'SelectColumn', options: statuses, searchableOptions };
                    const own = { $cells: { value: { disabled: true } } } as object;
                    const shown = await cell(select, 'approved', own);
                    expect(said(shown)).toBe('Approved');
                }
            });

            it('shows a value whose option is gone as it is', async () => {
                for (const searchableOptions of [false, true]) {
                    const select = { component: 'SelectColumn', options: statuses, searchableOptions };
                    const shown = await cell({ ...select, nullable: true, placeholder: 'No status' }, 'retired');
                    await waitFor(() => expect(said(shown)).toContain('retired'));
                    expect(said(shown)).not.toContain('No status');
                }
            });

            it("searches its options, and says how many it finds in the panel's language", async () => {
                const select = { component: 'SelectColumn', options: statuses, searchableOptions: true };
                await cell(select, 'pending', {}, inVietnamese);
                await click(await screen.findByText('Pending'));
                const input = await waitFor(() => {
                    const [found] = screen.getAllByRole<HTMLInputElement>('combobox').slice(-1);
                    expect(found.value, 'the choice stays on the button').toBe('');
                    return found;
                });
                await type(input, 'appr');
                await waitFor(() => expect(announced()).toContain(sayVietnamese('controls.results', { count: 1 })), {
                    timeout: 3000,
                });
                await type(input, 'zz');
                await waitFor(() => expect(announced()).toContain(sayVietnamese('forms.fields.select.empty')), {
                    timeout: 3000,
                });
            });

            it('names its button by its column and its choice', async () => {
                const select = { component: 'SelectColumn', options: statuses, searchableOptions: true };
                await cell(select, 'pending');
                await get('button', 'Value Pending');
                await cell({ ...select, nullable: true, placeholder: 'No status' });
                await get('button', 'Value No status');
            });

            it('starts a search again each time it opens', async () => {
                await cell({ component: 'SelectColumn', options: statuses, searchableOptions: true }, 'pending');
                await click(await screen.findByText('Pending'));
                const input = await get<HTMLInputElement>('combobox', 'Search Value');
                expect(input.placeholder).toBe('Search…');
                await type(input, 'appr');
                fireEvent.keyDown(input, { key: 'Escape' });
                await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Search Value' })).toBeNull());
                await click(await screen.findByText('Pending'));
                expect(await get('combobox', 'Search Value')).toHaveProperty('value', '');
            });

            it('names the related record that it holds, and writes the one that a search finds', async () => {
                answers(() => [{ value: '5', label: 'Go' }]);
                const select = { component: 'SelectColumn', relationship: { titleAttribute: 'name' } };
                await cell(select, '3', { $cells: { value: { label: 'Rust' } } } as object);
                const button = await get('button', 'Value Rust');
                expect(described(button), 'its name says the record once').toBe('');
                await click(button);
                await click(await get('option', 'Go'));
                expect(requests.map(({ url }) => url)).toEqual(['/admin/posts/columns/value/options']);
                expect(writes()).toEqual([['patch', '/admin/posts/1/columns/value', '5']]);
            });
        });
    });
}
