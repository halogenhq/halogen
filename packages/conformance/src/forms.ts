import type { ContentLocale, FormLocales } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { formPage, type Field } from './form-page';
import { blur, click, described, find, get, labelled, press, said, settle, tabTo, type } from './harness';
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
                    afterLabel: [{ type: 'text', text: 'Public', icon: 'globe' }],
                    belowContent: [{ type: 'characterCount' }],
                };
                await form.show([text('title', 'Title', slots)], { record: { title: 'Rust' } });
                await find({ text: 'Public' });
                await find({ text: '4 / 10' });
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

        it('keeps what the user types while it saves, as an unsaved change', async () => {
            const fields = [text('title', 'Title'), text('excerpt', 'Excerpt')];
            await form.show(fields, { record: { title: 'Async', excerpt: 'Short', version: 1 } });
            await write('Title', 'Async traits');
            const { options } = await form.save();
            options.onStart?.({} as never);
            await write('Title', 'Async traits, explained');
            const record = { id: 1, title: 'Async traits', excerpt: 'Short', version: 2 };
            await options.onSuccess?.({ props: { record }, flash: {} } as never, {} as never);
            options.onFinish?.({} as never);
            await settle();
            expect(await value('Title')).toBe('Async traits, explained');
            await find({ text: 'Unsaved changes' });
            expect(await form.saved()).toMatchObject({ title: 'Async traits, explained', version: 2 });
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

            it('sets no field on the View page, where one still copies', async () => {
                await form.show(fields, { page: 'view', record: { ...record, api_token: 'secret' } });
                await get('button', 'Copy');
                expect(screen.queryByRole('button', { name: 'Generate from title' })).toBeNull();
            });
        });
    });
}
