import type { FileDetails, Infolist, Resource } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it, vi } from 'vitest';
import type { SceneProps } from './case.gen';
import { click, described, find, focus, get, press, recordVisits, said, server, stage } from './harness';
import { posts } from './posts';
import type { Mount } from './scene';

export type EntriesOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for what each kind of entry shows of a value on a record's View page, and for what a form's
// field shows there for a resource without an infolist. The suite fails as `runCorpus` does, on a console error or an
// axe violation.
export function runEntries({ mount }: EntriesOptions): void {
    describe('on a View page', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const { requests, answers } = server();
        const visits = recordVisits();

        it('shows a callout and a text among its entries, in the card that they share', async () => {
            const components = [
                { component: 'TextEntry', name: 'views', label: 'Views' },
                { component: 'Callout', heading: 'Payment is late', status: 'warning' },
                { component: 'Text', content: 'Ask the customer first.' },
            ];
            const infolist = { columns: { default: 1 }, components } as unknown as Infolist;
            await scene.show({ infolist, record: { id: 1, views: 42 } });
            expect(said(await get('note'))).toContain('Payment is late');
            await find({ text: 'Ask the customer first.' });
            await scene.audit();
        });

        describe('an entry', () => {
            // The entry that shows `value`, in place of the infolist before it.
            const entry = async (component: object, value?: unknown, record: object = {}, props?: SceneProps) => {
                await scene.clear();
                const shown = { component: 'TextEntry', name: 'views', label: 'Views', ...component };
                const infolist = { columns: { default: 1 }, components: [shown] } as unknown as Infolist;
                await scene.show({ infolist, record: { id: 1, views: value, ...record }, props });
                return get('group', shown.label);
            };
            const shows = async (...shown: Parameters<typeof entry>) =>
                said(await entry(...shown))!.replace(/^Views ?/, '');

            it('shows a number, a boolean, a list and an object as text, or else its placeholder', async () => {
                expect(await shows({}, 42)).toBe('42');
                expect(await shows({}, true)).toBe('Yes');
                expect(await shows({}, ['rust', 'react'])).toBe('rust, react');
                expect(await shows({}, { a: 1 })).toBe('{"a":1}');
                expect(await shows({ placeholder: 'Not saved yet' })).toBe('Not saved yet');
                expect(await shows({ placeholder: 'No tags' }, [])).toBe('No tags');
                expect(await shows({}, null)).toBe('—');
                expect(screen.queryByRole('textbox')).toBeNull();
            });

            it('formats its value as a text column does', async () => {
                const labels = [{ value: 'review', label: 'In review' }];
                expect(await shows({ badge: true, labels }, 'review')).toBe('In review');
                expect(await shows({ numeric: { decimalPlaces: 2 }, suffix: ' min' }, 1234.5)).toBe('1,234.50 min');
                expect(await shows({ format: 'date' }, '2026-03-04')).toBe('Mar 4, 2026');
                expect(await shows({}, '2026-12-02T10:30:00Z')).toBe('Dec 2, 2026, 10:30 AM');
            });

            it("shows an amount in its record's own currency, with that currency's decimals", async () => {
                const money = { numeric: { currency: 'EUR' } };
                expect(await shows(money, 1500, { $currencies: { views: 'JPY' } })).toBe('¥1,500');
                expect(await shows(money, 1500, { $currencies: { views: 'USD' } })).toBe('$1,500.00');
                expect(await shows(money, 1500)).toBe('€1,500.00');
            });

            it.each(['UTC', 'America/New_York', 'Asia/Tokyo'])(
                "keeps a wall time's clock in a %s browser",
                async (zone) => {
                    vi.stubEnv('TZ', zone);
                    const props = { page: { panel: { timezone: 'Asia/Ho_Chi_Minh' } } };
                    try {
                        expect(await shows({ format: 'dateTime' }, '2026-03-04T09:30:00', {}, props)).toBe(
                            'Mar 4, 2026, 9:30 AM',
                        );
                        expect(await shows({ format: 'dateTime' }, '2026-03-04T09:30:00Z', {}, props)).toBe(
                            'Mar 4, 2026, 4:30 PM',
                        );
                    } finally {
                        vi.unstubAllEnvs();
                    }
                },
            );

            it('lists items up to its limit, and offers the rest where it expands', async () => {
                const tags = ['rust', 'react', 'inertia'];
                expect(await shows({ limitList: 2 }, tags)).toBe('rust, react and 1 more');
                const bullets = within(await entry({ bulleted: true }, tags)).getAllByRole('listitem');
                expect(bullets.map(said)).toEqual(tags);
                await entry({ limitList: 1, expandableLimitedList: true }, tags);
                const more = await get('button', 'Show 2 more');
                expect(more.getAttribute('aria-expanded')).toBe('false');
                await click(more);
                await get('button', 'Show less');
            });

            it('links its value to its URL, describes it with its tooltip, and copies it beside them', async () => {
                const url = (href: string): SceneProps => ({ entryUrls: { views: href } });
                await entry({ copyable: true, tooltip: 'Since launch' }, 42, {}, url('https://example.com/views'));
                const link = await get('link', '42');
                expect([link.getAttribute('href'), link.getAttribute('target')]).toEqual([
                    'https://example.com/views',
                    null,
                ]);
                expect(described(link)).toBe('Since launch');
                expect(link.contains(await get('button', 'Copy Views'))).toBe(false);
                await scene.audit();
                await entry({ openUrlInNewTab: true }, 42, {}, url('/views'));
                expect((await get('link', '42')).getAttribute('target')).toBe('_blank');
                await entry({ tooltip: 'Since launch' }, 42);
                expect(described(await get('button', '42'))).toBe('Since launch');
            });

            it("shows a value's icon in place of the entry's own, in its badge or before its text", async () => {
                const icons = [{ value: 'review', icon: 'eye' }];
                const icon = async (component: object, value: string) => {
                    const shown = await entry({ icon: 'circle', icons, ...component }, value);
                    await waitFor(() => expect(shown.querySelectorAll('svg')).toHaveLength(1));
                    return shown.querySelector('svg')!.innerHTML;
                };
                const own = await icon({}, 'draft');
                const eye = await icon({}, 'review');
                expect(eye).not.toBe(own);
                expect(await icon({ badge: true }, 'review')).toBe(eye);
            });

            it("shows its record's color, icon and tooltip in place of its own", async () => {
                const own = (state: object) => ({ $entries: { views: state } });
                const drawn = async (component: object, value: unknown, state: object = {}) => {
                    const shown = await entry(component, value, own(state));
                    await waitFor(() => expect(shown.querySelectorAll('svg')).toHaveLength(1));
                    return shown.querySelector('svg')!.innerHTML;
                };
                const eye = await drawn({ icon: 'eye' }, 'review');
                const icons = [{ value: 'review', icon: 'circle' }];
                expect(await drawn({ icons }, 'review', { icon: 'eye' })).toBe(eye);
                expect(await drawn({ badge: true, icons }, 'review', { icon: 'eye' })).toBe(eye);
                const flag = { component: 'IconEntry', boolean: true };
                expect(await drawn(flag, false, { icon: 'eye' })).toBe(eye);
                expect(await drawn({ component: 'IconEntry', icons }, 'review', { icon: 'eye' })).toBe(eye);

                const badge = { badge: true, colors: [{ value: 'review', color: 'warning' }] };
                const color = async (state: object) =>
                    (await entry(badge, 'review', own(state))).querySelector<HTMLElement>('[data-halogen-badge]')!
                        .dataset.halogenColor;
                expect([await color({}), await color({ color: 'danger' })]).toEqual(['warning', 'danger']);

                await entry({ tooltip: 'Since launch' }, 42, own({ tooltip: 'Since May' }));
                expect(described(await get('button', '42'))).toBe('Since May');
                await scene.audit();
            });

            it('runs the action after its value, where the record has a state for it', async () => {
                const action = { name: 'recount', label: 'Recount', requiresConfirmation: false };
                const page = async (suffixAction: object) => {
                    await scene.clear();
                    const views = { component: 'TextEntry', name: 'views', label: 'Views', suffixAction };
                    const infolist = { columns: { default: 1 }, components: [views] } as unknown as Infolist;
                    const record = { id: 1, title: 'Rust in production', views: 42 };
                    await scene.show({
                        resourcePage: 'view',
                        resource: { ...posts, infolist },
                        record,
                        headerActions: [],
                    });
                    await get('group', 'Views');
                };
                await page({ action });
                expect(screen.queryByRole('button', { name: 'Recount' })).toBeNull();
                await page({ action, state: {} });
                await click(await get('button', 'Recount'));
                expect(visits.map(({ path }) => path)).toEqual(['/admin/posts/1/actions/recount']);
            });

            it('keeps the name of a hidden label, and says its helper text', async () => {
                expect(await shows({ hiddenLabel: true, helperText: 'Since launch.' }, 42)).toMatch(
                    /^42 ?Since launch\.$/,
                );
            });

            it("reads a figure as its columns do, with the record's own maximum", async () => {
                const seats = { component: 'ProgressEntry', maxValue: 100 };
                const read = async () => (await get('progressbar', 'Views')).getAttribute('aria-valuetext');
                await entry(seats, 6, { $maxValues: { views: 80 } });
                expect(await read()).toBe('6 of 80');
                await entry(seats, 6);
                expect(await read()).toBe('6 of 100');
                const line = { component: 'SparklineEntry', placeholder: 'None' };
                await entry(line, [3, 1, 2]);
                await get('img', 'Lowest 1, highest 3, last 2');
                expect(await shows(line, null)).toBe('None');
            });

            it('says a boolean beside its icon, or names the icon by it, and names an icon by itself', async () => {
                const flag = { component: 'IconEntry', boolean: true };
                expect(await shows(flag, true)).toBe('Yes');
                expect(screen.queryByRole('img', { name: 'Yes' })).toBeNull();
                await entry({ ...flag, iconOnly: true }, false);
                await get('img', 'No');
                await entry({ component: 'IconEntry', placeholder: 'No icon' }, ['graduation-cap', null]);
                await get('img', 'Graduation cap');
                await find({ text: 'No icon' });
                await scene.audit();
            });

            it('shows a map as a table, a list of pairs in its order', async () => {
                const cells = async (...shown: Parameters<typeof entry>) =>
                    within(await entry(...shown))
                        .getAllByRole('row')
                        .map((row) => [...row.children].map(said));
                const settings = { component: 'KeyValueEntry', keyLabel: 'Setting' };
                expect(await cells(settings, { theme: 'dark', size: null })).toEqual([
                    ['Setting', 'Value'],
                    ['theme', 'dark'],
                    ['size', '—'],
                ]);
                await get('columnheader', 'Setting');
                await scene.audit();
                const pairs = [
                    ['wifi', 'forge-guest'],
                    ['door', '2468#'],
                ];
                expect(await cells({ component: 'KeyValueEntry' }, pairs)).toEqual([['Key', 'Value'], ...pairs]);
            });

            it('shows an image by its description, or its placeholder', async () => {
                const cover = { component: 'ImageEntry', alt: 'The cover', placeholder: 'No cover' };
                await entry(cover, 'https://example.com/cover.png');
                expect((await get('img', 'The cover')).getAttribute('src')).toBe('https://example.com/cover.png');
                expect(await shows(cover, null)).toBe('No cover');
                expect(await shows(cover, [{ name: 'Front.pdf' }, { name: 'Back', url: '/back.png' }])).toBe(
                    'Front.pdf',
                );
                await get('img', 'Back');
                const taken = [{ name: 'Front', url: '/front.png', caption: 'Photo by Ada Lovelace' }];
                expect(await shows(cover, taken)).toBe('Photo by Ada Lovelace');
                expect(await shows({ ...cover, stacked: true }, taken)).toBe('');
            });
        });

        describe('a repeatable entry', () => {
            const comments = {
                component: 'RepeatableEntry',
                name: 'comments',
                label: 'Comments',
                columns: {},
                placeholder: 'No comments yet',
                children: [{ component: 'TextEntry', name: 'body', label: 'Body' }],
            };
            const item = (body: string, urls: object = {}) => ({ values: { body }, urls });
            const show = async (component: object, record: object, lazyEntries?: object) => {
                await scene.clear();
                const infolist = { columns: {}, components: [component] };
                await scene.show({
                    resourcePage: 'view',
                    resource: { ...posts, infolist } as unknown as Resource,
                    record: { id: 1, title: 'Rust in production', ...record },
                    headerActions: [],
                    props: { page: { lazyEntries } },
                });
            };

            it('shows its entries for each of its records, or its placeholder', async () => {
                await show(comments, { comments: [item('First!', { body: '/comments/1' }), item('Second')] });
                await find({ text: 'Second' });
                expect(screen.getAllByRole('group', { name: 'Body' }).map(said)).toEqual([
                    expect.stringMatching(/^Body ?First!$/),
                    expect.stringMatching(/^Body ?Second$/),
                ]);
                expect((await get('link', 'First!')).getAttribute('href')).toBe('/comments/1');
                await scene.audit();
                await show(comments, { comments: [] });
                await find({ text: 'No comments yet' });
            });

            it('is labelled apart from an entry of the same name outside it', async () => {
                const components = [{ component: 'TextEntry', name: 'body', label: 'Summary' }, comments];
                await scene.show({
                    infolist: { columns: { default: 1 }, components } as unknown as Infolist,
                    record: { id: 1, body: 'Shipped', comments: [item('First!'), item('Second')] },
                });
                expect(said(await get('group', 'Summary'))).toMatch(/Shipped$/);
                expect(screen.getAllByRole('group', { name: 'Body' })).toHaveLength(2);
                await scene.audit();
            });

            it('waits in a lazy section, whose heading counts its records once they load', async () => {
                const children = [{ ...comments, hiddenLabel: true }];
                const section = { component: 'Section', heading: 'Comments', lazy: 'comments', children };
                await show(section, {});
                await get('heading', 'Comments');
                await find({ text: 'Loading Comments…' });
                await scene.audit();
                await show(section, {}, { comments: { values: { comments: [item('One'), item('Two')] }, urls: {} } });
                await get('heading', /^Comments ?2$/);
                await find({ text: 'Two' });
                expect(screen.queryByText('Loading Comments…')).toBeNull();
            });
        });

        describe('a file entry', () => {
            const photo: FileDetails = {
                name: 'doors.jpg',
                type: 'image/jpeg',
                viewer: 'image',
                size: 482_133,
                url: '/storage/doors.jpg?signature=a',
                downloadUrl: '/storage/doors.jpg?download&signature=a',
            };
            const deck: FileDetails = {
                ...photo,
                name: 'Shipping Rust.pdf',
                type: 'application/pdf',
                viewer: 'pdf',
                url: '/admin/uploads/pdf?file=a',
            };
            const talk: FileDetails = {
                ...photo,
                name: 'talk.mp3',
                type: 'audio/mpeg',
                viewer: 'audio',
                url: '/storage/talk.mp3',
            };
            const page: FileDetails = { name: 'page.html', size: 10, downloadUrl: '/storage/page.html?download' };

            async function show(...files: FileDetails[]) {
                const components = [{ component: 'FileEntry', name: 'files', label: 'Files' }];
                const infolist = { columns: { default: 1 }, components } as unknown as Infolist;
                await scene.show({ infolist, record: { id: 1, files } });
            }
            async function open(name: string) {
                const opener = await get('button', `Open ${name}`);
                await focus(opener);
                await click(opener);
                await get('dialog', name);
                return opener;
            }
            const viewer = () => screen.getByRole('dialog');
            const viewed = () => within(viewer()).getByRole('heading').textContent;

            it('lists each file with its type and size, and opens only those with a viewer', async () => {
                await show(photo, page, { name: 'gone.pdf' });
                await find({ text: 'JPEG · 482.1 kB' });
                await find({ text: 'HTML · 10 bytes' });
                await find({ text: 'Missing' });
                await scene.audit();
                await get('button', 'Open doors.jpg');
                expect(screen.queryAllByRole('button', { name: /^Open/ })).toHaveLength(1);
                expect((await get('link', 'Download doors.jpg')).getAttribute('href')).toBe(photo.downloadUrl);
                expect((await get('link', 'Download page.html')).getAttribute('href')).toBe(page.downloadUrl);
                expect(screen.queryByRole('link', { name: /gone/ })).toBeNull();
            });

            it('walks through the files with the arrows, says its place, and passes over one with no viewer', async () => {
                await show(photo, page, deck, talk);
                await open('doors.jpg');
                expect(said(viewer())).toContain('JPEG · 482.1 kB · 1 of 3');
                await scene.audit();
                await press(viewer(), 'ArrowRight');
                expect(viewer().querySelector('iframe')?.getAttribute('src')).toBe(deck.url);
                await press(viewer(), 'ArrowRight');
                // The player seeks with the arrows.
                await press(within(viewer()).getByLabelText('talk.mp3'), 'ArrowLeft');
                expect(viewed()).toBe('talk.mp3');
                await click(await get('button', 'Next file'));
                expect(viewed()).toBe('doors.jpg');
                await click(await get('button', 'Previous file'));
                expect(viewed()).toBe('talk.mp3');
            });

            it('zooms an image, whose arrows then scroll it', async () => {
                await show(photo, deck);
                await open('doors.jpg');
                expect((await get('button', 'Zoom out')).getAttribute('aria-disabled')).toBe('true');
                await click(await get('button', 'Zoom in'));
                const scroller = await get('group', 'Image at 150%');
                expect(scroller.tabIndex).toBe(0);
                await press(scroller, 'ArrowRight');
                expect(viewed()).toBe('doors.jpg');
                await press(scroller, '0');
                await press(await get('group', 'Image at 100%'), 'ArrowRight');
                expect(viewed()).toBe('Shipping Rust.pdf');
            });

            it('downloads the file, opens it in a tab that knows nothing of the page, and gives the focus back', async () => {
                await show(photo);
                const opener = await open('doors.jpg');
                expect(screen.queryByRole('button', { name: 'Next file' })).toBeNull();
                expect((await get('link', 'Download')).getAttribute('href')).toBe(photo.downloadUrl);
                const tab = await get('link', 'Open in a tab');
                expect(['href', 'target', 'rel'].map((name) => tab.getAttribute(name))).toEqual([
                    photo.url,
                    '_blank',
                    'noopener noreferrer',
                ]);
                await click(await get('button', 'Close'));
                await waitFor(() => expect(document.activeElement).toBe(opener));
            });

            it('offers the links in a browser that shows no PDF', async () => {
                Object.defineProperty(navigator, 'pdfViewerEnabled', { configurable: true, value: false });
                try {
                    await show(deck);
                    await open('Shipping Rust.pdf');
                    expect((await get('alert')).textContent).toMatch(/shows no PDFs/);
                    expect(viewer().querySelector('iframe')).toBeNull();
                    await get('link', 'Open in a tab');
                } finally {
                    Reflect.deleteProperty(navigator, 'pdfViewerEnabled');
                }
            });
        });

        describe('a field', () => {
            const field = async (component: object, value: unknown, props?: SceneProps) => {
                await scene.clear();
                const shown = { name: 'value', label: 'Value', required: false, ...component };
                const form = { columns: { default: 1 }, components: [shown] };
                await scene.show({
                    resourcePage: 'view',
                    resource: { ...posts, form } as unknown as Resource,
                    record: { id: 1, title: 'Rust in production', value },
                    headerActions: [],
                    props,
                });
                return get('group', 'Value');
            };
            const shows = async (...shown: Parameters<typeof field>) =>
                said(await field(...shown))!.replace(/^Value ?/, '');

            it('shows the label of its choice, or a dash, with no control nor help', async () => {
                const options = [{ value: 'review', label: 'In review' }];
                const status = { component: 'Select', options, placeholder: 'Pick one', helperText: 'Where it is.' };
                expect(await shows(status, 'review')).toBe('In review');
                expect(screen.queryByRole('combobox')).toBeNull();
                expect(await shows(status, null)).toBe('—');
                const tree = { component: 'TreeSelect', relationship: { titleAttribute: 'name', preload: true } };
                expect(await shows(tree, '2', { page: { optionLabels: { value: 'Rust' } } })).toBe('Rust');
            });

            it("shows a code by its name, one that the select doesn't offer included", async () => {
                const codes = (kind: string, ...codes: string[]) => ({
                    component: 'Select',
                    multiple: true,
                    optionsSource: { kind, codes },
                });
                const countries = await shows(codes('country', 'VN'), ['VN', 'SG']);
                expect(countries).toContain('Vietnam');
                expect(countries).toContain('Singapore');
                expect(await shows(codes('language', 'ak', 'tw'), ['tw'])).toBe('Akan (tw)');
            });

            it.each([
                ['Hi', 'Hi'],
                ['\u0085', '—'],
                ['\ufeff', '\ufeff'],
            ])('shows %j as text, with no stop for the keyboard', async (value, text) => {
                const shown = await field({ component: 'TextInput' }, value);
                expect(shown.querySelector('p')?.textContent).toBe(text);
                expect(shown.querySelector('[tabindex], [role="textbox"]')).toBeNull();
            });

            it('sets a number apart from a suffix in words, and shows a time of day as a column does', async () => {
                const text = async (suffix: string) =>
                    (await field({ component: 'TextInput', suffix }, 13)).textContent;
                expect(await text('min')).toContain('13\u00a0min');
                expect(await text('%')).toContain('13%');
                expect(await shows({ component: 'TimePicker' }, '18:00:00')).toBe('6:00 PM');
            });

            it('shows the day of a picker without its time as the picker does, in every time zone', async () => {
                const day = { component: 'DateTimePicker', withoutTime: true };
                for (const timezone of ['America/New_York', 'Asia/Ho_Chi_Minh']) {
                    const zone = { page: { panel: { timezone } } };
                    expect(await shows(day, '2026-12-02T00:00:00Z', zone)).toBe('Dec 2, 2026');
                    expect(await shows(day, '2026-12-02T18:30:00Z', zone)).toBe('Dec 2, 2026');
                }
            });

            it('renders Markdown, sanitized', async () => {
                await field({ component: 'MarkdownEditor', toolbarButtons: [] }, '**Bold**<script>alert(1)</script>');
                expect((await screen.findByText('Bold')).tagName).toBe('STRONG');
                expect(document.querySelector('script')).toBeNull();
            });

            it("shows a rich editor's custom block as the server previews it", async () => {
                answers(() => ({ config: { meetup_id: 12 }, preview: '<h3>Rust night</h3>' }));
                await field(
                    {
                        component: 'RichEditor',
                        toolbarButtons: [],
                        fileAttachmentsAcceptedFileTypes: [],
                        customBlocks: [{ id: 'meetup-card', label: 'Meetup card' }],
                    },
                    '<p>Hi</p><div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:12}"></div>',
                );
                await get('heading', 'Rust night');
                await find({ text: 'Hi' });
                await waitFor(() =>
                    expect(requests.map(({ url }) => url)).toEqual([
                        '/admin/posts/fields/value/blocks/meetup-card/preview?record=1',
                    ]),
                );
            });
        });
    });
}
