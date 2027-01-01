import { formDraftKey, trackVisits, type ContentLocale, type FormLocales } from '@halogenhq/core';
import { suggestEdits } from '@halogenhq/core/assistant-context';
import { router } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { formPage, type Field } from './form-page';
import {
    announced,
    blur,
    choose,
    click,
    described,
    find,
    focus,
    get,
    labelled,
    press,
    said,
    settle,
    tabTo,
    type,
} from './harness';
import { posts } from './posts';
import type { Mount } from './scene';

const text = (name: string, label: string, more: object = {}): Field => ({
    component: 'TextInput',
    name,
    label,
    required: false,
    ...more,
});
const toggle = (name: string, label: string): Field => ({ component: 'Toggle', name, label, required: false });
const value = async (label: string) => (await labelled(label)).value;
const write = async (label: string, to: string) => type(await labelled(label), to);
// A control that the page hides, or doesn't draw, has no role.
const isShown = (label: string) => screen.queryByRole('textbox', { name: label }) !== null;
const push = async (name: string | RegExp) => click(await get('button', name));

// Asks the panel whether a visit may leave the page, as Inertia's router does before it sends one.
function mayLeave(visit: object = {}): boolean {
    const url = new URL('/admin/comments', location.href);
    const given = { url, method: 'get', async: false, prefetch: false, only: [], except: [], reset: [], ...visit };
    return document.dispatchEvent(new CustomEvent('inertia:before', { detail: { visit: given }, cancelable: true }));
}
const mayClose = () => window.dispatchEvent(new Event('beforeunload', { cancelable: true }));

// Tells the panel that a visit starts or finishes, as Inertia's router does.
async function announce(event: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${event}`, { detail: { visit: { method } } }));
    await settle();
}

export type FormsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each thing that a form does around its fields: their conditions and headings, the values
// that one takes from another, the hooks on the server and the actions beside the fields. A test reads the values as the
// form's save sends them, and fails as `runCorpus`'s do, on a console error or an axe violation.
export function runForms({ mount }: FormsOptions): void {
    describe('a form', { timeout: 20_000 }, () => {
        const form = formPage(mount);

        describe('shows its fields', () => {
            it('while their conditions hold, and sends nothing of a hidden one', async () => {
                const published = { op: 'isTrue', field: 'published' };
                const kicker = text('kicker', 'Kicker', { visibleWhen: published, requiredWhen: published });
                await form.show([text('title', 'Title'), toggle('published', 'Published'), kicker], {
                    record: { title: 'Hello', published: false, kicker: 'Rust' },
                });
                await labelled('Title');
                expect(isShown('Kicker')).toBe(false);
                expect(await form.saved()).toEqual({ title: 'Hello', published: false });
                await click(await get('switch', 'Published'));
                expect(isShown('Kicker')).toBe(true);
                expect((await labelled('Kicker')).required).toBe(true);
                expect(await form.saved()).toEqual({ title: 'Hello', published: true, kicker: 'Rust' });
                await form.audit();
            });

            it('disabled or read-only, which send nothing, under their hints and hidden labels', async () => {
                await form.show(
                    [
                        text('code', 'Code', { readOnly: true, hint: 'Fixed' }),
                        text('notes', 'Notes', { disabledOn: ['edit'] }),
                        text('title', 'Title', { hiddenLabel: true }),
                    ],
                    { record: { code: 'A1', notes: 'n', title: 'T' } },
                );
                const code = await labelled('Code');
                expect([code.readOnly, code.disabled, described(code)]).toEqual([true, false, 'Fixed']);
                expect((await labelled('Notes')).disabled).toBe(true);
                expect(await form.saved()).toEqual({ title: 'T' });
                await form.audit();
            });

            it('with an error in place of a condition that never settles', async () => {
                await form.show([text('code', 'Code', { hiddenWhen: { op: 'filled', field: 'code' } })], {
                    record: { code: 'x' },
                });
                const code = await labelled('Code');
                expect(code.disabled).toBe(true);
                expect(described(code)).toBe("This field can't be worked out. Tell an admin.");
            });

            it('with the focus on the one that asks for it', async () => {
                await form.show([text('title', 'Title'), text('code', 'Code', { autofocus: true })]);
                const code = await labelled('Code');
                await waitFor(() => expect(document.activeElement).toBe(code));
            });

            it('in groups and fieldsets, whose conditions hide what they hold', async () => {
                const callout = {
                    component: 'Callout',
                    heading: 'Saving publishes the post',
                    description: 'Readers see it at once.',
                    status: 'warning',
                };
                const group = {
                    component: 'Group',
                    visibleWhen: { op: 'isTrue', field: 'published' },
                    children: [text('title', 'Title'), callout],
                };
                const stats = { component: 'Fieldset', label: 'Stats', children: [text('views', 'Views')] };
                await form.show([toggle('published', 'Published'), group, stats], {
                    record: { published: false, title: 'A', views: '3' },
                });
                within(await get('group', 'Stats')).getByLabelText('Views');
                expect([isShown('Title'), screen.queryByRole('note')]).toEqual([false, null]);
                await click(await get('switch', 'Published'));
                expect(isShown('Title')).toBe(true);
                expect(said(within(await get('note')).getByRole('heading'))).toBe('Warning: Saving publishes the post');
                expect(said(await get('note'))).toContain('Readers see it at once.');
                await form.audit();
            });

            it('of a related record as a form of its own, and sends none of it while it hides', async () => {
                const customer = {
                    component: 'Fieldset',
                    label: 'Customer',
                    columns: {},
                    relationship: { name: 'customer', key: 'id', label: 'Customer' },
                    visibleWhen: { op: 'isTrue', field: 'known' },
                    children: [
                        text('email', 'Email'),
                        text('phone', 'Phone', { visibleWhen: { op: 'filled', field: 'email' } }),
                    ],
                };
                await form.show([text('contact', 'Contact'), toggle('known', 'Known'), customer], {
                    record: {
                        contact: 'shop',
                        known: true,
                        customer: { id: 7, email: 'ada@example.com', phone: '1' },
                    },
                });
                const fields = within(await get('group', 'Customer'));
                fields.getByRole('textbox', { name: 'Phone' });
                await type(fields.getByRole('textbox', { name: 'Email' }), '');
                expect(fields.queryByRole('textbox', { name: 'Phone' })).toBeNull();
                expect(await form.saved()).toMatchObject({ contact: 'shop', customer: { id: 7, email: '' } });
                await click(await get('switch', 'Known'));
                expect(screen.queryByRole('group', { name: 'Customer' })).toBeNull();
                expect(await form.saved()).toEqual({ contact: 'shop', known: false });
            });

            it("beside its entries, whose values come from the record and aren't sent", async () => {
                const words = { component: 'TextEntry', name: 'word_count', label: 'Words', hiddenOn: ['create'] };
                await form.show([text('title', 'Title'), words], { record: { title: 'Hello', word_count: 3 } });
                expect(said(await get('group', 'Words'))).toContain('3');
                expect(await form.saved()).toEqual({ title: 'Hello' });
                await form.clear();
                await form.show([text('title', 'Title'), words]);
                await labelled('Title');
                expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
            });

            it('with the HTML of an entry that the server rendered, and any other value as text', async () => {
                const bio = { component: 'TextEntry', name: 'bio', label: 'Bio', html: true };
                const speakers = {
                    component: 'Repeater',
                    name: 'speakers',
                    label: 'Speakers',
                    required: false,
                    default: [],
                    columns: {},
                    children: [text('name', 'Name'), { ...bio, name: 'about', label: 'About' }],
                };
                await form.show([text('title', 'Title'), { ...bio, name: 'title', label: 'As shown' }, bio, speakers], {
                    record: {
                        title: '<b>Hello</b>',
                        bio: '<b>Ada</b>',
                        speakers: [{ name: 'Grace', about: '<b>Grace</b>' }],
                    },
                });
                const rendered = await get('group', 'Bio');
                await waitFor(() => expect(rendered.querySelector('b')?.textContent).toBe('Ada'));
                const beside = await get('group', 'As shown');
                await waitFor(() => expect(said(beside)).toContain('<b>Hello</b>'));
                expect(beside.querySelector('b')).toBeNull();
                const typed = await get('group', 'About');
                await waitFor(() => expect(said(typed)).toContain('<b>Grace</b>'));
                expect(typed.querySelector('b')).toBeNull();
            });

            it('with the HTML that the server rendered of a field beside the entry, and the text in the field', async () => {
                const summary = { component: 'TextEntry', name: 'summary', label: 'As shown', html: true };
                await form.show([text('summary', 'Summary'), summary], {
                    record: { summary: 'Wash *cold*', $html: { summary: 'Wash <em>cold</em>' } },
                });
                const shown = await get('group', 'As shown');
                await waitFor(() => expect(shown.querySelector('em')?.textContent).toBe('cold'));
                expect(await value('Summary')).toBe('Wash *cold*');
                expect(await form.saved()).toEqual({ summary: 'Wash *cold*' });
            });

            it("with the label of an item's entry, beside an entry of the same name", async () => {
                const bio = { component: 'TextEntry', name: 'bio', label: 'Bio' };
                const speakers = {
                    component: 'Repeater',
                    name: 'speakers',
                    label: 'Speakers',
                    required: false,
                    default: [],
                    columns: {},
                    children: [text('name', 'Name'), { ...bio, label: 'About' }],
                };
                await form.show([bio, speakers], {
                    record: {
                        bio: 'Ada',
                        speakers: [
                            { name: 'Grace', bio: 'Admiral' },
                            { name: 'Alan', bio: 'Runner' },
                        ],
                    },
                });
                expect(said(await get('group', 'Bio'))).toMatch(/Ada$/);
                await waitFor(() => expect(screen.getAllByRole('group', { name: 'About' })).toHaveLength(2));
            });

            it('as values on the View page', async () => {
                const repeater = {
                    component: 'Repeater',
                    name: 'members',
                    label: 'Members',
                    required: false,
                    default: [],
                    columns: {},
                    children: [text('name', 'Name')],
                };
                await form.show([text('title', 'Title'), repeater], {
                    page: 'view',
                    record: { title: 'Hello', members: [{ name: 'Ada' }] },
                });
                expect(said(await get('group', 'Title'))).toContain('Hello');
                expect(said(await get('group', 'Name'))).toContain('Ada');
                expect(screen.queryByRole('textbox')).toBeNull();
                expect(screen.queryByRole('button', { name: 'Add to Members' })).toBeNull();
                expect(screen.queryByRole('button', { name: /^Delete/ })).toBeNull();
                await form.audit();
            });

            it("as amounts and with their units on the View page, as the form's inputs show them", async () => {
                const input = (name: string, props: object) => text(name, name, props);
                const fields = [
                    input('fee', { type: 'number', currency: 'USD', minorUnits: true, suffix: '/month' }),
                    input('time', { type: 'number', suffix: 'min' }),
                    input('blank', { type: 'number', suffix: '%' }),
                ];
                await form.show(fields, { page: 'view', record: { fee: 1999, time: 14, blank: null } });
                expect(said(await get('group', 'fee'))).toContain('$19.99/month');
                expect(said(await get('group', 'time'))).toMatch(/14\s?min/);
                expect(said(await get('group', 'blank'))).not.toContain('%');
            });
        });

        it('shows an amount in the currency that another field holds, as the user changes it', async () => {
            const fields = [
                text('currency', 'Currency'),
                text('total', 'Total', { type: 'number', currency: 'USD', currencyFrom: 'currency', minorUnits: true }),
            ];
            await form.show(fields, { record: { currency: 'EUR', total: 1999 } });
            const total = await labelled('Total');
            expect(total.value).toBe('19.99');
            await find({ text: '€' });
            await type(await labelled('Currency'), 'JPY');
            await find({ text: '¥' });
            expect((await labelled('Total')).value).toBe('1,999');
            await type(await labelled('Currency'), '');
            await find({ text: '$' });
            expect((await labelled('Total')).value).toBe('19.99');
            await form.clear();
            await form.show(fields, { page: 'view', record: { currency: 'KWD', total: 1999 } });
            expect(said(await get('group', 'Total'))).toMatch(/KWD\s?1\.999/);
        });

        describe('says about a field', () => {
            it('that it is required, for sight and for screen readers alike, unless it opts out', async () => {
                await form.show([text('title', 'Title', { required: true })]);
                expect((await labelled('Title')).required).toBe(true);
                expect(screen.getByText('*').getAttribute('aria-hidden')).toBe('true');
                await find({ text: 'required' });
                await form.clear();
                await form.show([
                    text('title', 'Title', { required: true, withoutRequiredMark: true }),
                    text('code', 'Code'),
                ]);
                await labelled('Title');
                expect(screen.queryByText('*')).toBeNull();
            });

            it('nothing of what it requires on the View page, which takes no input', async () => {
                const items = {
                    component: 'Repeater',
                    name: 'items',
                    label: 'Items',
                    required: true,
                    default: [],
                    columns: {},
                    table: [{ label: 'Product', required: true }],
                    children: [text('product', 'Product', { required: true })],
                };
                await form.show([items], { page: 'view', record: { items: [{ product: 'Desk lamp' }] } });
                await get('columnheader', 'Product');
                expect(screen.queryAllByText('*')).toEqual([]);
            });

            it("the server's HTML for a Markdown hint and helper text", async () => {
                await form.show([
                    text('title', 'Title', {
                        hintHtml: 'Starts with <code>https://</code>',
                        helperTextHtml: 'See <a href="https://theforge.test/style">the style guide</a>.',
                    }),
                ]);
                expect(described(await labelled('Title'))).toContain('Starts with https://');
                expect(screen.getByText('https://').tagName).toBe('CODE');
                expect((await get('link', 'the style guide')).getAttribute('href')).toBe('https://theforge.test/style');
            });

            it("what its hint's icon stands for, in a tooltip that the keyboard reaches", async () => {
                const hint = { hintIcon: 'info', hintIconTooltip: 'Shown in search results.' };
                await form.show([text('title', 'Title', hint)]);
                await tabTo(await get('button', 'Shown in search results.'));
                expect(said(await get('tooltip'))).toBe('Shown in search results.');
            });

            it('what its slots hold after the label and under the input, such as the characters it holds', async () => {
                const slots = {
                    maxLength: 10,
                    helperText: 'Shown in search results.',
                    afterLabel: [{ type: 'text', text: 'Public', icon: 'globe' }],
                    belowContent: [{ type: 'characterCount' }],
                };
                await form.show([text('title', 'Title', slots)], { record: { title: 'Rust' } });
                await find({ text: 'Public' });
                const [count] = await find({ text: '4 / 10' });
                expect(count, 'one row holds the helper text and the count').toBe(
                    screen.getByText('Shown in search results.').nextElementSibling,
                );
                await write('Title', 'Rust and Laravel');
                await find({ text: '16 / 10' });
            });
        });

        describe('with a translatable field', () => {
            const translated = (...more: ContentLocale[]) => ({
                resource: {
                    form: {
                        ...posts.form,
                        locales: {
                            available: [{ code: 'en', label: 'English' }, { code: 'vi', label: 'Vietnamese' }, ...more],
                            active: 'en',
                        } satisfies FormLocales,
                    },
                },
                record: { title: { en: 'Meetup', vi: 'Gặp mặt' }, code: 'A1' },
            });
            const fields = [text('title', 'Title', { translatable: true, required: true }), text('code', 'Code')];
            const two = async () => click(await get('button', 'Show two languages'));

            afterEach(() => localStorage.clear());

            it('shows one language, or two whose inputs each write their own', async () => {
                await form.show(fields, translated());
                await labelled('Title');
                await two();
                expect([await value('Title (English)'), await value('Title (Vietnamese)')]).toEqual([
                    'Meetup',
                    'Gặp mặt',
                ]);
                await form.audit();
                await write('Title (Vietnamese)', 'Buổi gặp mặt');
                await write('Title (English)', 'Meetups');
                expect(await form.saved()).toEqual({ title: { en: 'Meetups', vi: 'Buổi gặp mặt' }, code: 'A1' });
                await two();
                expect(await value('Title')).toBe('Meetups');
                expect(isShown('Title (Vietnamese)')).toBe(false);
            });

            it('shows a language in turn, names it in the address, and keeps what the user typed in the other', async () => {
                await form.show(fields, {
                    ...translated(),
                    props: { page: { url: '/admin/posts/1/edit?tab=seo' } },
                });
                await write('Title', 'Meetups');
                await push('Vietnamese');
                expect(await value('Title')).toBe('Gặp mặt');
                expect(vi.mocked(router.replace).mock.calls).toEqual([
                    [
                        {
                            url: '/admin/posts/1/edit?tab=seo&locale=vi',
                            preserveScroll: true,
                            preserveState: true,
                        },
                    ],
                ]);
                await push('English, required');
                expect(await value('Title')).toBe('Meetups');
                expect(await form.saved()).toEqual({ title: { en: 'Meetups', vi: 'Gặp mặt' }, code: 'A1' });
            });

            it('marks the language that a required field lacks, and the one that the server refused', async () => {
                await form.show(fields, { ...translated(), record: { title: {}, code: 'A1' } });
                await get('button', 'English, required, with a field left blank');
                await get('button', 'Vietnamese, with a field left blank');
                await form.refused({ 'title.vi': 'The title (Vietnamese) is too long.' });
                await get('button', 'Vietnamese, with errors');
                await form.audit();
            });

            it('requires it in the languages that need a value alone', async () => {
                await form.show(fields, translated());
                await two();
                expect((await labelled('Title (English)')).required).toBe(true);
                expect((await labelled('Title (Vietnamese)')).required).toBe(false);
            });

            it("shows each language's error under its own input", async () => {
                await form.show(fields, translated());
                await two();
                await form.refused({ 'title.vi': 'The title (Vietnamese) is too long.' });
                expect(described(await labelled('Title (Vietnamese)'))).toBe('The title (Vietnamese) is too long.');
                expect(described(await labelled('Title (English)'))).toBe('');
            });

            it('trades the two as the user picks the second, and offers the second among several', async () => {
                await form.show(fields, translated({ code: 'fr', label: 'French' }));
                await two();
                await click(
                    within(await get('group', 'Content language')).getByRole('button', { name: /^Vietnamese/ }),
                );
                expect(screen.getAllByRole('textbox', { name: /^Title/ }).map((input) => input.id)).toEqual([
                    'title',
                    'en.title',
                ]);
                const second = within(await get('group', 'Second content language'));
                await click(second.getByRole('button', { name: 'French' }));
                expect(await value('Title (French)')).toBe('');
                expect(isShown('Title (English)')).toBe(false);
            });

            it('keeps the second language for the next form', async () => {
                await form.show(fields, translated());
                await two();
                await form.clear();
                await form.show(fields, translated());
                await labelled('Title (Vietnamese)');
                await two();
                await form.clear();
                await form.show(fields, translated());
                await labelled('Title');
            });
        });

        describe('derives a slug from a title', () => {
            const fields = [
                text('title', 'Title'),
                text('slug', 'Slug', { deriveFrom: { field: 'title', using: 'slug' } }),
            ];

            it('until the user edits the slug', async () => {
                await form.show(fields);
                await write('Title', 'Hello World');
                expect(await value('Slug')).toBe('hello-world');
                await write('Slug', 'hi');
                await write('Title', 'Hello again');
                expect(await form.saved()).toEqual({ title: 'Hello again', slug: 'hi' });
            });

            it("on an edit page too, but not over a slug that isn't the title's", async () => {
                for (const [slug, derived] of [
                    ['latest', 'latest'],
                    ['news', 'old-news'],
                ]) {
                    await form.show(fields, { record: { title: 'News', slug } });
                    await write('Title', 'Old news');
                    expect(await value('Slug')).toBe(derived);
                    await form.clear();
                }
            });
        });

        describe('with a live field', () => {
            const room = {
                component: 'Select',
                name: 'room',
                label: 'Room',
                required: false,
                options: [{ value: 'hall', label: 'Hall' }],
            };
            const venue = (live: object | undefined = {}) => [
                text('venue', 'Venue', { live }),
                text('capacity', 'Capacity', { type: 'number' }),
                text('notes', 'Notes'),
                room,
            ];
            const names = async (label: string) => {
                await press(await get('combobox', label), 'ArrowDown');
                await get('listbox');
                const shown = screen.getAllByRole('option').map(said);
                await press(document.activeElement!, 'Escape');
                return shown;
            };

            it("sends the form's state as it changes, and shows what the hook changed", async () => {
                const held = form.holds();
                await form.show(venue());
                await write('Venue', 'Toong');
                expect(held.map(({ url, body }) => [url, body])).toEqual([
                    [
                        '/admin/posts/form-state',
                        {
                            action: 'create',
                            field: 'venue',
                            state: { venue: 'Toong', capacity: null, notes: '', room: null },
                        },
                    ],
                ]);
                await held[0].answer({
                    state: { capacity: 120 },
                    fields: { notes: { hidden: true }, room: { options: [{ value: 'loft', label: 'Loft' }] } },
                });
                expect([await value('Capacity'), isShown('Notes')]).toEqual(['120', false]);
                expect(await names('Room')).toEqual(['Loft']);
                expect(await form.saved()).toEqual({ venue: 'Toong', capacity: 120, room: null });
            });

            it('drops an answer that a later change overtook', async () => {
                const held = form.holds();
                await form.show(venue());
                await write('Venue', 'Toong');
                await write('Venue', 'Dreamplex');
                expect(held.map(({ body }) => body.state.venue)).toEqual(['Toong', 'Dreamplex']);
                await held[1].answer({ state: { capacity: 80 } });
                await held[0].answer({ state: { capacity: 120 } });
                expect(await value('Capacity')).toBe('80');
            });

            it('keeps what the user edited while the answer was on its way', async () => {
                const held = form.holds();
                await form.show(venue());
                await write('Venue', 'Toong');
                await write('Capacity', '30');
                await held[0].answer({ state: { capacity: 120, notes: 'Bring a badge' } });
                expect([await value('Capacity'), await value('Notes')]).toEqual(['30', 'Bring a badge']);
            });

            it('saves once a waiting change is sent and answered', async () => {
                const held = form.holds();
                await form.show(venue({ debounce: 5000 }));
                await write('Venue', 'Toong');
                expect(held).toEqual([]);
                await push('Create');
                expect(
                    held.map(({ body }) => body.state.venue),
                    'the save sends the waiting change',
                ).toEqual(['Toong']);
                expect(form.visits, 'and waits for its answer').toEqual([]);
                await held[0].answer({ state: { capacity: 120 } });
                await waitFor(() => expect(form.visits.map(({ data }) => data)).toMatchObject([{ capacity: 120 }]));
            });

            it('saves once the visit in flight has finished', async () => {
                await form.show(venue());
                await labelled('Venue');
                await announce('start', 'get');
                await push('Create');
                expect(form.visits, 'the save waits for the visit').toEqual([]);
                await announce('finish', 'get');
                expect(form.visits).toHaveLength(1);
            });

            it('waits for a save to finish before it sends a change', async () => {
                const held = form.holds();
                await form.show(venue());
                await labelled('Venue');
                await announce('start', 'post');
                await write('Venue', 'Toong');
                expect(held).toEqual([]);
                await announce('finish', 'post');
                expect(held.map(({ body }) => body.state.venue)).toEqual(['Toong']);
            });

            it("offers the options that the hook set in place of a relationship's records or a standard's codes", async () => {
                const host = {
                    ...room,
                    name: 'host_id',
                    label: 'Host',
                    options: undefined,
                    relationship: { titleAttribute: 'name' },
                };
                const country = {
                    ...room,
                    name: 'country',
                    label: 'Country',
                    options: undefined,
                    optionsSource: { kind: 'country', codes: ['VN', 'SG'] },
                };
                const held = form.holds();
                await form.show([...venue(), host, country]);
                await write('Venue', 'Toong');
                await held[0].answer({
                    fields: {
                        host_id: { options: [{ value: '7', label: 'Toong staff' }] },
                        country: { options: [{ value: 'VN', label: 'Vietnam' }] },
                    },
                });
                expect([await names('Host'), await names('Country')]).toEqual([['Toong staff'], ['Vietnam']]);
                await write('Venue', 'Dreamplex');
                await held[1].answer({ fields: { country: { options: [] } } });
                expect(await names('Country')).toEqual(['No options found']);
                expect(held, 'the select searches no records').toHaveLength(2);
            });

            it('waits for the user to leave it, or to stop typing, when it asks to', async () => {
                const held = form.holds();
                await form.show(venue({ onBlur: true }));
                const input = await labelled('Venue');
                await type(input, 'Toong');
                expect(held).toEqual([]);
                await blur(input);
                expect(held).toHaveLength(1);
                await blur(input);
                expect(held).toHaveLength(1);
                await form.clear();

                await form.show(venue({ debounce: 300 }));
                await write('Venue', 'To');
                await write('Venue', 'Toong');
                expect(held).toHaveLength(1);
                await waitFor(() => expect(held).toHaveLength(2));
                expect(held[1].body.state.venue).toBe('Toong');
            });

            it('sends nothing from a field that has no hook', async () => {
                await form.show(venue().map((field) => ({ ...field, live: undefined })));
                await write('Venue', 'Toong');
                expect(form.requests).toEqual([]);
            });
        });

        describe("with an item's live field", () => {
            const lineup = {
                component: 'Repeater',
                name: 'speakers',
                label: 'Speakers',
                required: false,
                default: [],
                columns: {},
                minItems: 2,
                itemLabel: 'name',
                cloneable: true,
                children: [text('name', 'Name', { live: {} }), text('role', 'Role'), text('bio', 'Bio')],
            };
            const first = async () => (await screen.findAllByLabelText('Name'))[0];
            // Which items show their Bio, by name.
            const bios = () =>
                screen.getAllByRole('group').flatMap((item) => {
                    const name = within(item).queryAllByRole<HTMLInputElement>('textbox', { name: 'Name' });
                    if (name.length !== 1 || !within(item).queryByRole('button', { name: /^Delete/ })) return [];
                    return [[name[0].value, within(item).queryByRole('textbox', { name: 'Bio' }) !== null]];
                });

            it("sends its path in the form, and sets the item's own fields by theirs", async () => {
                const held = form.holds();
                await form.show([{ ...lineup, minItems: 1 }]);
                await type(await first(), 'Grace');
                expect(held.map(({ body }) => body.field)).toEqual(['speakers.0.name']);
                await held[0].answer({
                    state: { 'speakers.0.role': 'Grace speaks' },
                    fields: { 'speakers.0.role': { disabled: true }, 'speakers.0.bio': { hidden: true } },
                });
                expect([await value('Role'), (await labelled('Role')).disabled, isShown('Bio')]).toEqual([
                    'Grace speaks',
                    true,
                    false,
                ]);
                expect(await form.saved()).toEqual({ speakers: [{ name: 'Grace' }] });
            });

            it('keeps what the hook changed on its item as the items move, are added and are deleted', async () => {
                const held = form.holds();
                await form.show([lineup]);
                await type(await first(), 'Grace');
                await push('Move Item 2 up');
                await held[0].answer({ fields: { 'speakers.0.bio': { hidden: true } } });
                expect(bios()).toEqual([
                    ['', true],
                    ['Grace', false],
                ]);
                await push('Move Grace up');
                await push('Duplicate Item 2');
                expect(bios()).toEqual([
                    ['Grace', false],
                    ['', true],
                    ['', true],
                ]);
                await push('Delete Grace');
                expect(bios()).toEqual([
                    ['', true],
                    ['', true],
                ]);
            });
        });

        describe('with unsaved changes', () => {
            const fields = [text('title', 'Title'), text('code', 'Code')];
            const record = { title: 'Async', code: 'A1' };
            const isUnsaved = () => screen.queryByText('Unsaved changes') !== null;

            it("says so until its values are the record's again", async () => {
                await form.show(fields, { record });
                await labelled('Title');
                expect(isUnsaved()).toBe(false);
                await write('Title', 'Async traits');
                expect(isUnsaved()).toBe(true);
                await write('Title', 'Async');
                expect(isUnsaved()).toBe(false);
            });

            it('asks before the user leaves them, and goes on with the visit once the user discards them', async () => {
                await form.show(fields, { record });
                await labelled('Title');
                expect([mayLeave(), mayClose()]).toEqual([true, true]);
                await write('Title', 'Async traits');
                expect(
                    [{ method: 'patch' }, { prefetch: true }, { only: ['navigationBadges'] }].map(mayLeave),
                    'a write, a prefetch and a partial reload stay on the page',
                ).toEqual([true, true, true]);
                expect(screen.queryByRole('alertdialog')).toBeNull();
                expect([mayLeave(), mayClose()]).toEqual([false, false]);
                await get('alertdialog', 'Discard your changes?');
                await form.audit();
                await push('Keep editing');
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                expect([form.visits, await value('Title')]).toEqual([[], 'Async traits']);
                expect(mayLeave()).toBe(false);
                await push('Discard changes');
                expect(form.visits.map(({ method, path }) => [method, path])).toEqual([['get', '/admin/comments']]);
            });

            it('asks nothing on a panel without the alerts', async () => {
                const props = { page: { panel: { withoutUnsavedChangesAlerts: true } } };
                await form.show(fields, { record, props });
                await write('Title', 'Async traits');
                expect([mayLeave(), mayClose()]).toEqual([true, true]);
            });

            it('starts from the draft that the browser kept, and forgets it once the user discards it', async () => {
                const key = formDraftKey('posts', '1');
                const draft = { version: null, values: { title: 'Async traits' } };
                const kept = new Map<string, unknown>([[key, draft]]);
                vi.mocked(router.restore).mockImplementation((name = 'default') => kept.get(name));
                vi.mocked(router.remember).mockImplementation((data, name = 'default') => void kept.set(name, data));
                await form.show(fields, { record });
                await find({ text: 'Restored unsaved changes' });
                expect([await value('Title'), await value('Code'), isUnsaved()]).toEqual(['Async traits', 'A1', true]);
                await form.audit();
                await push('Discard changes');
                expect([await value('Title'), isUnsaved(), kept.get(key)]).toEqual(['Async', false, null]);
                // A reload that left before the discard lands after it, with the draft as it read it.
                kept.set(key, draft);
                document.dispatchEvent(new CustomEvent('inertia:success', { detail: { page: {} } }));
                await settle();
                expect([await value('Title'), kept.get(key)]).toEqual(['Async', null]);
            });

            it('offers what a save of this tab changed too, once the user comes back to the page from before it', async () => {
                const stop = trackVisits();
                await announce('start', 'patch');
                await announce('finish', 'patch');
                window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
                const draft = { version: null, values: { title: 'Async traits' } };
                vi.mocked(router.restore).mockImplementation((name) =>
                    name === formDraftKey('posts', '1') ? draft : undefined,
                );
                await form.show(fields, { record });
                await find({ text: 'Restored unsaved changes' });
                const { options } = form.visits.at(-1)!;
                expect(options.only).toEqual(['record', 'actionStates']);
                options.onStart?.({} as never);
                const saved = { ...record, title: 'Async in Rust', code: 'B2' };
                await options.onSuccess?.({ props: { record: saved } } as never, {} as never);
                await get('button', 'Review changes');
                expect([await value('Title'), await value('Code')]).toEqual(['Async traits', 'B2']);
                await form.audit();
                stop();
            });

            it('goes on with what the user typed while a create ran in the edit page that it opens', async () => {
                await form.show(fields);
                await write('Title', 'Async');
                const { options } = await form.save();
                await write('Code', 'B2');
                const saved = { id: 1, title: 'Async', code: '' };
                const resource = { ...posts, form: { ...posts.form, components: fields } };
                const page = { component: 'Halogen/Resources/Edit', props: { resource, record: saved } } as never;
                options.onBeforeUpdate?.(page);
                await form.clear();
                await form.show(fields, { record: saved });
                await find({ text: 'Restored unsaved changes' });
                expect([await value('Title'), await value('Code'), isUnsaved()]).toEqual(['Async', 'B2', true]);
                await options.onSuccess?.(page, {} as never);
                options.onFinish?.({} as never);
            });

            it('derives a slug from the title of a draft without one, and keeps the slug that a draft holds', async () => {
                const slugged = [fields[0], text('slug', 'Slug', { deriveFrom: { field: 'title', using: 'slug' } })];
                const open = async (values: object) => {
                    vi.mocked(router.restore).mockImplementation((name) =>
                        name === formDraftKey('posts') ? { version: null, values } : undefined,
                    );
                    await form.show(slugged);
                    return value('Slug');
                };
                expect(await open({ title: 'Web Assembly', slug: 'wasm' })).toBe('wasm');
                await form.clear();
                expect(await open({ title: 'Web Assembly' })).toBe('web-assembly');
                await write('Title', 'Rust');
                expect(await value('Slug')).toBe('rust');
            });

            it('has none as it opens over a text that its editor writes in another form', async () => {
                const tools = { toolbarButtons: [['bold', 'link'], ['bulletList']] };
                const body = { component: 'RichEditor', name: 'body', label: 'Body', required: false, ...tools };
                const html = '<p>Hello</p><ul><li>One</li></ul>';
                await form.show([{ ...body, fileAttachmentsAcceptedFileTypes: [] }], { record: { body: html } });
                await get('textbox', 'Body');
                await settle();
                expect(isUnsaved()).toBe(false);
                expect(await form.saved()).toEqual({ body: html });
            });
        });

        describe('says of a save', () => {
            const fields = [
                text('notes', 'Notes', { disabled: true }),
                text('title', 'Title'),
                text('code', 'Code'),
                text('kicker', 'Kicker'),
            ];
            const record = { notes: 'n', title: 'Async', code: 'A1', kicker: 'Rust' };
            const status = () => announced().join(' ');
            const alerts = async () => {
                await get('button', 'Try again');
                return screen.getAllByRole('alert').map(said);
            };

            it('that it runs, then how many fields the server refused, which it goes through', async () => {
                await form.show(fields, { record });
                await write('Title', 'Async traits');
                const { options } = await form.save();
                options.onStart?.({} as never);
                await waitFor(() => expect(status()).toContain('Saving…'));
                expect(status()).not.toContain('Unsaved changes');
                await options.onError?.({ notes: 'Locked.', code: 'Taken.', kicker: 'Too short.' }, {} as never);
                options.onFinish?.({} as never);
                await waitFor(async () => expect(document.activeElement).toBe(await labelled('Code')));
                expect(status()).toMatch(/3 errors\s*Unsaved changes/);
                await form.audit();
                await push('3 errors');
                expect(document.activeElement).toBe(await labelled('Kicker'));
            });

            const versioned = { ...record, $version: '"v1"' };

            // Saves the form, whose answer never comes.
            const lose = async () => {
                const { options } = await form.save();
                options.onStart?.({} as never);
                options.onNetworkError?.(new Error('dropped') as never);
                options.onFinish?.({} as never);
                await settle();
            };

            const goBackOnline = async () => {
                window.dispatchEvent(new Event('online'));
                await settle();
            };

            it.each([
                ["Not saved, you're offline", false],
                ["The server didn't answer. Check whether it was saved", true],
            ])('“%s”, and sends an edit again on demand or once back online', async (failure, onLine) => {
                const online = vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(onLine);
                try {
                    await form.show(fields, { record: versioned });
                    await write('Title', 'Async traits');
                    for (const again of [() => push('Try again'), goBackOnline]) {
                        await lose();
                        expect((await alerts()).join()).toContain(failure);
                        await form.audit();
                        const count = form.visits.length;
                        await again();
                        await waitFor(() => expect(form.visits).toHaveLength(count + 1));
                        const { data, options: retried } = form.visits.at(-1)!;
                        expect(data).toMatchObject({ title: 'Async traits' });
                        retried.onStart?.({} as never);
                        await waitFor(() => expect(status()).toContain('Saving…'));
                        expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
                        retried.onFinish?.({} as never);
                        await settle();
                    }
                } finally {
                    online.mockRestore();
                }
            });

            it('that no answer came to a create, which goes again on demand alone', async () => {
                await form.show(fields);
                await write('Title', 'Async traits');
                await lose();
                expect((await alerts()).join()).toContain('Check whether it was saved before you try again');
                await goBackOnline();
                expect(form.visits).toHaveLength(1);
                await push('Try again');
                await waitFor(() => expect(form.visits).toHaveLength(2));
            });

            it('that a live answer failed, which it asks for again before it goes', async () => {
                const held = form.holds();
                await form.show([text('title', 'Title', { live: { onBlur: true } }), text('code', 'Code')], {
                    record: { title: 'Async', code: 'A1' },
                });
                await write('Title', 'Async traits');
                await push('Save changes');
                await waitFor(() => expect(held).toHaveLength(1));
                await held[0].fail(500, 'Failed');
                expect((await alerts()).join()).toMatch(/Not saved ?Try again/);
                expect(form.visits).toHaveLength(0);
                await push('Try again');
                await waitFor(() => expect(held).toHaveLength(2));
                await held[1].answer({ state: { code: 'ASYNC' }, fields: {} });
                await waitFor(() => expect(form.visits).toHaveLength(1));
                expect(form.visits[0].data).toMatchObject({ title: 'Async traits', code: 'ASYNC' });
            });

            it('that it failed as the server broke', async () => {
                await form.show(fields, { record });
                await write('Title', 'Async traits');
                const { options } = await form.save();
                options.onStart?.({} as never);
                options.onHttpException?.({ status: 500 } as never);
                options.onFinish?.({} as never);
                await settle();
                expect((await alerts()).join()).toMatch(/Not saved ?Try again/);
            });

            it('that it went on its own, some time after the last change', async () => {
                await form.show(fields, { record, resource: { autosave: 20 } });
                await write('Title', 'Async traits');
                await waitFor(() => expect(form.visits).toHaveLength(1));
                const { data, options } = form.visits[0];
                expect(data).toMatchObject({ title: 'Async traits' });
                options.onStart?.({} as never);
                const saved = { props: { record: { id: 1, ...record, title: 'Async traits' } }, flash: {} };
                await options.onSuccess?.(saved as never, {} as never);
                options.onFinish?.({} as never);
                await waitFor(() => expect(status()).toMatch(/(^|\s)Saved/));
            });
        });

        it('asks which value to keep of the fields that another save changed too, and saves the choice', async () => {
            const codes = (name: string, label: string, kind: string, ...of: string[]) => ({
                component: 'Select',
                name,
                label,
                required: false,
                optionsSource: { kind, codes: of },
            });
            const fields = [
                text('title', 'Title'),
                codes('country', 'Country', 'country', 'JP', 'VN', 'SG'),
                codes('spoken', 'Language', 'language', 'en', 'ak', 'tw'),
            ];
            await form.show(fields, { record: { title: 'Async', country: 'JP', spoken: 'en', $version: '"v1"' } });
            await choose('Country', 'Vietnam');
            await choose('Language', 'Akan (ak)');
            const { options } = await form.save();
            options.onStart?.({} as never);
            const theirs = { title: 'Async traits', country: 'SG', spoken: 'tw' };
            await options.onSuccess?.(
                { props: {}, flash: { conflict: { version: '"v2"', theirs } } } as never,
                {} as never,
            );
            options.onFinish?.({} as never);
            const dialog = within(await get('alertdialog', 'Someone else saved changes first'));
            for (const name of ['Vietnam', 'Singapore', 'Akan (ak)', 'Akan (tw)']) dialog.getByText(name);
            await form.audit();
            const country = within(dialog.getByRole('radiogroup', { name: 'Country' }));
            await click(country.getByRole('radio', { name: 'Use theirs' }));
            await click(dialog.getByRole('button', { name: 'Save' }));
            await waitFor(() => expect(form.visits).toHaveLength(2));
            expect(form.visits[1].data).toEqual({ title: 'Async traits', country: 'SG', spoken: 'ak' });
            expect(form.visits[1].options.headers).toEqual({ 'If-Match': '"v2"' });
        });

        it('saves with what a save button sets, which it offers until the form holds it', async () => {
            const stage = {
                component: 'Select',
                name: 'stage',
                label: 'Stage',
                required: false,
                options: [
                    { value: 'draft', label: 'Draft' },
                    { value: 'published', label: 'Published' },
                ],
            };
            const saveButtons = [
                { name: 'publish', label: 'Publish', values: { stage: 'published' } },
                { name: 'withdraw', label: 'Withdraw', values: { stage: 'draft' } },
            ];
            await form.show([text('title', 'Title'), stage], {
                record: { title: 'Spring', stage: 'draft' },
                resource: { form: { ...posts.form, saveButtons } },
            });
            const publish = await get<HTMLButtonElement>('button', 'Publish');
            expect(screen.queryByRole('button', { name: 'Withdraw' })).toBeNull();
            expect(publish.type, "Enter sends the form's own save").toBe('button');
            await click(publish);
            await waitFor(() => expect(form.visits).toHaveLength(1));
            const { path, query, data } = form.visits[0];
            expect([path, query.get('_button')]).toEqual(['/admin/posts/1', 'publish']);
            expect(data).toMatchObject({ title: 'Spring', stage: 'draft' });
            await choose('Stage', 'Published');
            await get('button', 'Withdraw');
            expect(screen.queryByRole('button', { name: 'Publish' })).toBeNull();
        });

        describe("with the assistant's suggestions", () => {
            const show = async (component: string, value: string) => {
                const field = { component, name: 'body', label: 'Body', required: false, toolbarButtons: [] };
                const files = { fileAttachmentsAcceptedFileTypes: [] };
                await form.show([{ ...field, ...files }], { record: { body: '' }, resource: { openToAi: true } });
                await get('textbox', 'Body');
                suggestEdits(crypto.randomUUID(), {
                    resource: 'posts',
                    key: 1,
                    suggestions: [{ field: 'body', label: 'Body', value }],
                });
                return get('note');
            };

            it('shows one under its field, and writes it once the user accepts it', async () => {
                const note = await show('Textarea', 'Async traits are stable.');
                await within(note).findByText('Async traits are stable.');
                expect((await get<HTMLTextAreaElement>('textbox', 'Body')).value).toBe('');
                await form.audit();
                await push('Accept');
                expect(screen.queryByRole('note')).toBeNull();
                expect(await form.saved()).toEqual({ body: 'Async traits are stable.' });
            });

            // The page's policy may let images from other sites in, so a value that a record told the model to write
            // could carry the form's data out as it shows, with no click.
            it('loads no image of one, and links no page out of the panel', async () => {
                const markdown = [
                    '![chart](https://evil.example/chart.png?title=secret)',
                    '<img src="https://evil.example/pixel.png?title=secret">',
                    '[the post](/admin/posts/1) and [more](https://evil.example/more?title=secret)',
                ].join('\n\n');
                const drawn = await show('MarkdownEditor', markdown);
                await within(drawn).findByRole('link', { name: 'the post' });
                expect(drawn.querySelector('img')).toBeNull();
                expect([...drawn.querySelectorAll('a')].map((link) => link.getAttribute('href'))).toEqual([
                    '/admin/posts/1',
                ]);
                expect(drawn.textContent).toContain('chart');
                expect(drawn.textContent).toContain('more');
                await form.clear();

                const image = '<img src="https://evil.example/pixel.png?title=secret">';
                const written = await show('RichEditor', `<p>Hello</p>${image}`);
                await waitFor(() => expect(written.textContent).toContain(image));
                expect(written.querySelector('img')).toBeNull();
            });
        });

        it('keeps what the user types while it saves, as an unsaved change', async () => {
            const fields = [text('title', 'Title'), text('excerpt', 'Excerpt')];
            await form.show(fields, { record: { title: 'Async', excerpt: 'Short', $version: '"v1"' } });
            await write('Title', 'Async traits');
            const { options } = await form.save();
            options.onStart?.({} as never);
            await write('Title', 'Async traits, explained');
            const record = { id: 1, title: 'Async traits', excerpt: 'Short', $version: '"v2"' };
            await options.onSuccess?.({ props: { record }, flash: {} } as never, {} as never);
            options.onFinish?.({} as never);
            await settle();
            expect(await value('Title')).toBe('Async traits, explained');
            await find({ text: 'Unsaved changes' });
            expect(await form.saved()).toMatchObject({ title: 'Async traits, explained' });
            expect(form.visits.at(-1)!.options.headers).toEqual({ 'If-Match': '"v2"' });
        });

        describe('with live validation', () => {
            it('asks the server to validate a field alone once the user leaves it, and leaves others to the save', async () => {
                await form.show([
                    text('name', 'Name', { required: true }),
                    text('email', 'Email', { required: true, liveValidation: true }),
                ]);
                const email = await labelled('Email');
                await type(email, 'ada@theforge.test');
                expect(form.validations, 'nothing goes while the user types').toEqual([]);
                await blur(email);
                await write('Name', 'Ada');
                await blur(await labelled('Name'));
                expect(
                    form.validations.map(({ method, url, headers }) => [
                        method,
                        new URL(url).pathname,
                        headers.get('Precognition-Validate-Only'),
                    ]),
                ).toEqual([['POST', '/admin/posts', 'email']]);
            });

            it("shows the server's refusal and leaves the focus where the user went", async () => {
                await form.show([text('email', 'Email', { liveValidation: true }), text('name', 'Name')]);
                vi.mocked(globalThis.fetch).mockImplementationOnce(async () => {
                    const headers = { 'Content-Type': 'application/json', Precognition: 'true' };
                    const errors = { email: ['Use your own address.'] };
                    return new Response(JSON.stringify({ message: 'Invalid.', errors }), { status: 422, headers });
                });
                const email = await labelled('Email');
                await focus(email);
                await type(email, 'ada');
                const name = await labelled('Name');
                name.focus();
                await find({ text: 'Use your own address.' });
                await settle();
                expect(document.activeElement).toBe(name);
            });
        });

        describe('with the actions beside its fields', () => {
            const action = (name: string, label: string, more: object = {}) => ({
                name,
                label,
                requiresConfirmation: false,
                ...more,
            });
            const slug = { type: 'set', field: 'slug', from: 'title', using: 'slug' };
            const fields = [
                text('title', 'Title'),
                text('slug', 'Slug', { hintActions: [action('generate', 'Generate from title', { transform: slug })] }),
                text('api_token', 'API token', {
                    suffixActions: [
                        action('regenerate', 'Regenerate', { icon: 'refresh-cw' }),
                        action('copy', 'Copy', { icon: 'copy', transform: { type: 'copy', field: 'api_token' } }),
                    ],
                }),
                {
                    component: 'Actions',
                    actions: [{ ...action('check-links', 'Check links'), requiresConfirmation: true }],
                },
            ];
            const record = { title: 'Hello, World!', slug: '', api_token: '' };
            const show = (formActions: Record<string, object>) => form.show(fields, { record, props: { formActions } });

            it("runs one on the server with the form's state, and shows the values it set", async () => {
                const held = form.holds();
                await show({ regenerate: {} });
                await push('Regenerate');
                expect(held.map(({ url, body }) => [url, body])).toEqual([
                    ['/admin/posts/form-actions/regenerate', { action: 'update', key: '1', state: record }],
                ]);
                expect((await get('button', 'Regenerate')).getAttribute('aria-busy')).toBe('true');
                await held[0].answer({
                    state: { api_token: 'new-token' },
                    fields: {},
                    notification: { title: 'Token regenerated', status: 'success' },
                });
                expect(await value('API token')).toBe('new-token');
                await find({ text: 'Token regenerated' });
            });

            it('keeps a value that the user edited while it ran, and leaves for the page that it redirects to', async () => {
                const held = form.holds();
                await show({ regenerate: {} });
                await push('Regenerate');
                await write('API token', 'typed');
                await held[0].answer({ state: { api_token: 'new-token' }, redirect: '/admin/users' });
                expect(await value('API token')).toBe('typed');
                expect(form.visits.map(({ path }) => path)).toEqual(['/admin/users']);
            });

            it('says why the server refuses one', async () => {
                const held = form.holds();
                await show({ regenerate: {} });
                await push('Regenerate');
                await held[0].fail(403, 'Only admins regenerate tokens.');
                await find({ text: 'Only admins regenerate tokens.' });
            });

            it("shows one only where the server's states say, and asks first when it requires confirmation", async () => {
                const held = form.holds();
                await show({ 'check-links': {} });
                await push('Check links');
                expect(screen.queryByRole('button', { name: 'Regenerate', hidden: true })).toBeNull();
                expect(held).toEqual([]);
                const confirm = within(await get('alertdialog', 'Check links')).getByRole('button', {
                    name: 'Check links',
                });
                await waitFor(() => expect(document.activeElement, 'the focus starts on the button').toBe(confirm));
                await form.audit();
                await click(confirm);
                expect(held.map(({ url }) => url)).toEqual(['/admin/posts/form-actions/check-links']);
            });

            it('asks for the input of one in a modal, which keeps its errors and closes once it has run', async () => {
                const held = form.holds();
                const quote = action('quote', 'Quote the hours', { schema: [text('hours', 'Hours')] });
                await form.show([text('fee', 'Fee', { suffixActions: [quote] })], {
                    record: { fee: '' },
                    props: { formActions: { quote: {} } },
                });
                await push('Quote the hours');
                const dialog = within(await get('dialog', 'Quote the hours'));
                expect(held).toEqual([]);
                await type(await dialog.findByLabelText('Hours'), '0');
                await form.audit();
                const submit = () => click(dialog.getByRole('button', { name: 'Quote the hours' }));
                await submit();
                expect(held.map(({ url, body }) => [url, body])).toEqual([
                    [
                        '/admin/posts/form-actions/quote',
                        { action: 'update', key: '1', state: { fee: '' }, input: { hours: '0' } },
                    ],
                ]);
                expect(form.visits, "the page's own form isn't submitted").toEqual([]);
                await held[0].fail(422, 'Invalid.', { hours: ['Enter at least an hour.'] });
                await dialog.findByText('Enter at least an hour.');

                await type(dialog.getByLabelText('Hours'), '3');
                await submit();
                await held[1].answer({ state: { fee: '120.00' }, fields: {} });
                await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                expect(await value('Fee')).toBe('120.00');
            });

            it('disables one that the policy denies, and says why', async () => {
                await show({ regenerate: { disabled: true, tooltip: 'Only admins regenerate tokens.' } });
                await push('Regenerate');
                expect(form.requests).toEqual([]);
                await tabTo(await get('button', 'Regenerate'));
                await find({ text: 'Only admins regenerate tokens.' });
            });

            it('leaves no empty row where it shows none of a row', async () => {
                const row = async () => (await labelled('API token')).closest('[data-halogen-field]')!.parentElement!;
                await show({ 'check-links': {} });
                await get('button', 'Check links');
                expect((await row()).lastElementChild).toHaveProperty('hidden', false);
                await form.clear();
                await show({});
                expect((await row()).lastElementChild).toHaveProperty('hidden', true);
            });

            it('sets a field from another, and copies one, without a request', async () => {
                const writeText = vi.fn(async () => {});
                Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
                await show({});
                await push('Generate from title');
                expect(await value('Slug')).toBe('hello-world');
                await write('API token', 'secret');
                await push('Copy');
                await find({ text: 'Copied to the clipboard' });
                expect(writeText).toHaveBeenCalledWith('secret');
                expect(form.requests).toEqual([]);
            });

            it('says that it copied nothing on a page without a clipboard, as over HTTP', async () => {
                Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true });
                await show({});
                await push('Copy');
                await find({ text: "Couldn't copy. Select the text and copy it." });
            });

            it('sets no field on the View page, where one still copies', async () => {
                await form.show(fields, { page: 'view', record: { ...record, api_token: 'secret' } });
                await get('button', 'Copy');
                expect(screen.queryByRole('button', { name: 'Generate from title' })).toBeNull();
            });
        });
    });
}
