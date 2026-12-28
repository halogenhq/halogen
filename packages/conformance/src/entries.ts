import type { Infolist, Resource } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it, vi } from 'vitest';
import type { SceneProps } from './case.gen';
import { click, described, find, get, said, server, stage } from './harness';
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

        describe('a field', () => {
            const field = async (component: object, value: unknown) => {
                await scene.clear();
                const shown = { name: 'value', label: 'Value', required: false, ...component };
                const form = { columns: { default: 1 }, components: [shown] };
                await scene.show({
                    resourcePage: 'view',
                    resource: { ...posts, form } as unknown as Resource,
                    record: { id: 1, title: 'Rust in production', value },
                    headerActions: [],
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
