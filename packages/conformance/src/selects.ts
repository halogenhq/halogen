import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it, vi } from 'vitest';
import { formPage, type Field } from './form-page';
import {
    announced,
    chooseFiles,
    click,
    find,
    focus,
    get,
    inVietnamese,
    labelled,
    press,
    said,
    sayVietnamese,
    type,
} from './harness';
import { posts } from './posts';
import type { Mount } from './scene';

const status = {
    component: 'Select',
    options: [
        { value: 'draft', label: 'Draft' },
        { value: 'published', label: 'Published' },
    ],
};
const author = { component: 'Select', relationship: { titleAttribute: 'name' } };
const input = (name: string, label: string, more: object = {}) => ({
    component: 'TextInput',
    name,
    label,
    required: false,
    ...more,
});
// The create form of a related resource, as the server answers it.
const tag = {
    heading: 'Create tag',
    resource: 'tags',
    resourceUrl: '/admin/tags',
    form: {
        columns: {},
        components: [
            input('name', 'Name', { required: true }),
            input('slug', 'Slug', { deriveFrom: { field: 'name', using: 'slug' } }),
            input('color', 'Color'),
        ],
    },
    optionLabels: {},
    fileUrls: {},
    downloadUrls: {},
};
const people = [
    { value: '1', label: 'Ann' },
    { value: '2', label: 'Bao' },
];

const select = () => get<HTMLInputElement>('combobox', 'Title');
const pick = async (option: string) => click(await get('option', option));
const names = () => screen.getAllByRole('option').map(said);
const isDisabled = (element: Element) => element.getAttribute('aria-disabled') === 'true';
const held = (value: unknown, optionLabel: unknown) => ({
    value,
    page: { props: { page: { optionLabels: { title: optionLabel } } } },
});

export type SelectsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each way that a user chooses from a list of a form: a list that the page holds, one that
// it searches on the server, one that another field narrows, a tree and a table. A test reads the choice as the form's
// save sends it, and fails as `runCorpus`'s do, on a console error or an axe violation.
export function runSelects({ mount }: SelectsOptions): void {
    describe('a select', { timeout: 20_000 }, () => {
        const form = formPage(mount);
        const optionRequests = () => form.requests.filter(({ url }) => url.includes('/options'));
        const fieldOf = (field: Field, { value, page }: ReturnType<typeof held>) => form.field(field, value, page);

        describe('of the options that it holds', () => {
            it('shows the chosen option and writes another', async () => {
                await form.field(status, 'draft');
                const trigger = await select();
                expect(said(trigger)).toContain('Draft');
                await click(trigger);
                await pick('Published');
                expect(said(trigger)).toContain('Published');
                expect(await form.written()).toBe('published');
                await form.audit();
            });

            it('writes the option chosen with the keyboard, and closes on Escape without one', async () => {
                for (const searchable of [false, true]) {
                    await form.field({ ...status, searchable }, null);
                    const box = await select();
                    await focus(box);
                    await press(box, 'ArrowDown');
                    await get('listbox');
                    expect(box.getAttribute('aria-expanded')).toBe('true');
                    await press(document.activeElement!, 'Escape');
                    await waitFor(() => expect(box.getAttribute('aria-expanded')).toBe('false'));
                    expect(await form.written()).toBeNull();
                    await form.clear();
                }
            });

            it('clears the choice of a nullable column with the button beside it', async () => {
                for (const searchable of [false, true]) {
                    await form.field({ ...status, searchable, nullable: true }, 'draft');
                    await click(await get('button', 'Clear'));
                    expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
                    expect(await form.written()).toBeNull();
                    await form.audit();
                    await form.clear();
                }
            });

            it("keeps a nullable column's choice without a clear button when the placeholder isn't selectable", async () => {
                await form.field({ ...status, nullable: true, withoutSelectablePlaceholder: true }, 'draft');
                await select();
                expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
            });

            it('writes a list when it chooses several, and offers no more at its most', async () => {
                await form.field({ ...status, multiple: true }, ['draft']);
                await click(await select());
                await pick('Published');
                expect(await form.written()).toEqual(['draft', 'published']);
                await form.audit();
                await form.clear();

                await form.field({ ...status, multiple: true, maxItems: 1 }, ['draft']);
                await click(await select());
                expect(isDisabled(await get('option', 'Published'))).toBe(true);
                expect(isDisabled(await get('option', 'Draft'))).toBe(false);
            });

            it('writes what the user finds in a search', async () => {
                await form.field({ ...status, searchable: true });
                const input = await select();
                await type(input, 'Pub');
                await get('option', 'Published');
                expect(names()).toEqual(['Published']);
                await pick('Published');
                expect(await form.written()).toBe('published');
                await form.audit();
                await form.clear();

                await form.field({ ...status, searchable: true, multiple: true }, ['published']);
                await press(await select(), 'ArrowDown');
                await pick('Draft');
                expect(await form.written()).toEqual(['published', 'draft']);
            });

            it('shows option groups under their headings and keeps disabled options from being chosen', async () => {
                await form.field({
                    ...status,
                    options: [{ value: 'any', label: 'Anywhere' }],
                    optionGroups: [{ label: 'France', options: [{ value: 'paris', label: 'Paris' }] }],
                    disabledOptions: ['any'],
                });
                await click(await select());
                await find({ text: 'France' });
                expect(isDisabled(await get('option', 'Anywhere'))).toBe(true);
                await pick('Paris');
                expect(await form.written()).toBe('paris');
            });

            it('shows each option with its image, its icon and its description', async () => {
                const ann = { value: '1', label: 'Ann', description: 'Section editor', image: '/storage/ann.png' };
                const bao = { value: '2', label: 'Bao', icon: 'user' };
                await form.field({ ...status, options: [ann, bao], searchable: true });
                await press(await select(), 'ArrowDown');
                const option = await get('option', /Ann/);
                expect(said(option)).toContain('Section editor');
                expect(option.querySelector('img')?.getAttribute('src')).toBe('/storage/ann.png');
                expect((await get('option', 'Bao')).querySelector('svg')).not.toBeNull();
            });

            it('shows its own message when there is no option', async () => {
                for (const searchable of [false, true]) {
                    await form.field({ ...status, options: [], searchable, emptyMessage: 'No reviewers yet.' });
                    await press(await select(), 'ArrowDown');
                    await find({ text: 'No reviewers yet.' });
                    await form.clear();
                }
            });

            it('selects the chosen label as its list opens, but not what opened it by typing', async () => {
                await form.field({ ...status, options: people, searchable: true }, '1');
                const input = await select();
                input.setSelectionRange(3, 3);
                await click(input);
                expect([input.selectionStart, input.selectionEnd]).toEqual([0, 3]);
                await press(input, 'Escape');
                await focus(input);
                await type(input, 'A');
                await get('option', 'Ann');
                expect(input.selectionStart).toBe(input.selectionEnd);
            });

            it('moves a chosen option of a reorderable select, which writes the new order', async () => {
                const languages = {
                    ...status,
                    options: [
                        { value: 'vi', label: 'Vietnamese' },
                        { value: 'en', label: 'English' },
                    ],
                    multiple: true,
                    reorderable: true,
                };
                await form.field(languages, ['vi', 'en']);
                expect(isDisabled(await get('button', 'Move Vietnamese back'))).toBe(true);
                await get('button', 'Reorder Vietnamese');
                await click(await get('button', 'Move Vietnamese forward'));
                expect(await form.written()).toEqual(['en', 'vi']);
                await form.audit();
                await form.clear();

                await form.field({ ...languages, readOnly: true }, ['vi', 'en']);
                expect((await select()).readOnly).toBe(true);
                expect(screen.queryByRole('button', { name: /Move/ })).toBeNull();
            });

            it('shows a read-only choice as text, which the user may focus but not change', async () => {
                await form.field({ ...status, nullable: true, readOnly: true }, 'draft');
                const trigger = await select();
                expect(trigger.disabled).toBe(false);
                expect(trigger.getAttribute('aria-readonly')).toBe('true');
                expect(screen.queryByRole('button', { name: 'Clear' })).toBeNull();
            });

            it("announces what a search finds and the chip that it removes, in the panel's language", async () => {
                const page = { props: { page: inVietnamese } };
                await form.field({ ...status, searchable: true, multiple: true }, ['draft'], page);
                const input = await select();
                await type(input, 'pub');
                await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
                await type(input, 'zz');
                const empty = sayVietnamese('forms.fields.select.empty');
                await waitFor(() => expect(announced()).toContain(empty), { timeout: 3000 });
                await click(await get('button', sayVietnamese('forms.fields.select.remove', { label: 'Draft' })));
                const removed = sayVietnamese('controls.removed', { label: 'Draft' });
                await waitFor(() => expect(announced()).toContain(removed));
            });
        });

        describe('of codes', () => {
            const source = (kind: string, ...codes: string[]) => ({
                component: 'Select',
                optionsSource: { kind, codes },
            });
            const countries = {
                component: 'Select',
                searchable: true,
                optionsSource: { kind: 'country', codes: ['DE', 'AT', 'VN'], preferred: ['VN'] },
            };

            it("names the codes in the panel's language, with the preferred ones first", async () => {
                await form.field(countries, 'DE', { props: { page: inVietnamese } });
                const input = await select();
                expect(input.value).toBe('Đức');
                await press(input, 'ArrowDown');
                await get('option', 'Áo');
                expect(names()).toEqual(['Việt Nam', 'Áo', 'Đức']);
                await pick('Việt Nam');
                expect(await form.written()).toBe('VN');
            });

            it('finds a country by its code', async () => {
                await form.field(countries);
                await type(await select(), 'de');
                await get('option', 'Germany');
                expect(names()).toEqual(['Germany']);
            });

            it('names a value that it leaves out, and keeps it', async () => {
                const zones = source('timeZone', 'Asia/Bangkok', 'Asia/Ho_Chi_Minh');
                for (const searchable of [false, true]) {
                    await form.field({ ...zones, searchable }, 'Asia/Saigon');
                    const box = await select();
                    expect(box.value || said(box)).toContain('Asia/Saigon (GMT+7)');
                    await press(box, 'ArrowDown');
                    await get('option', 'Asia/Ho Chi Minh (GMT+7)');
                    expect(names()).toEqual(['Asia/Bangkok (GMT+7)', 'Asia/Ho Chi Minh (GMT+7)']);
                    await press(document.activeElement!, 'Escape');
                    expect(await form.written()).toBe('Asia/Saigon');
                    await form.clear();
                }
            });

            it('tells apart two languages of one name, also a value that it leaves out', async () => {
                await form.field(source('language', 'ak', 'tw'), 'tw');
                const box = await select();
                expect(said(box)).toContain('Akan (tw)');
                await press(box, 'ArrowDown');
                await get('option', 'Akan (ak)');
                expect(names()).toEqual(['Akan (ak)', 'Akan (tw)']);
                await form.clear();
                await form.field(source('language', 'ak', 'en'), 'tw');
                expect(said(await select())).toContain('Akan (tw)');
            });

            it('names each of several languages', async () => {
                const languages = { ...source('language', 'en', 'vi'), multiple: true };
                await form.field(languages, ['vi', 'pt-BR']);
                expect(said(await select())).toContain('Vietnamese, Portuguese (Brazil)');
                await form.clear();
                await form.field({ ...languages, searchable: true }, ['vi', 'pt-BR']);
                await find({ text: 'Portuguese (Brazil)' });
                await get('button', 'Remove Vietnamese');
            });
        });

        describe('of the records of a relationship', () => {
            it("writes the records chosen from the server's search, starting with their preloaded labels", async () => {
                form.answers(() => people);
                await fieldOf({ ...author, multiple: true }, held(['7'], [{ value: '7', label: 'Rust' }]));
                await find({ text: 'Rust' });
                await press(await select(), 'ArrowDown');
                await pick('Ann');
                expect(await form.written()).toEqual(['7', '1']);
                expect(optionRequests()[0].url).toBe('/admin/posts/fields/title/options?record=1');
                await form.audit();
            });

            it('preloads the records, leaving out the record being edited', async () => {
                const parent = { titleAttribute: 'name', preload: true, ignoreRecord: true };
                await form.field({ ...author, relationship: parent });
                await waitFor(() =>
                    expect(optionRequests().map(({ url, params }) => [url, params])).toEqual([
                        ['/admin/posts/fields/title/options?record=1', { page: 1 }],
                    ]),
                );
            });

            it('waits for the typing to pause before it searches', async () => {
                form.answers(() => people);
                const relationship = { titleAttribute: 'name', preload: true };
                await form.field({ ...author, relationship, searchDebounce: 300 });
                const input = await select();
                await waitFor(() => expect(optionRequests()).toHaveLength(1));
                for (const text of ['A', 'An', 'Ann']) await type(input, text);
                await waitFor(() => expect(optionRequests().at(-1)?.params?.search).toBe('Ann'));
                expect(optionRequests()).toHaveLength(2);
            });

            it('finds the options of a search-results select on the server as the user types', async () => {
                form.answers(() => [{ value: 'France', label: 'France' }]);
                await form.field({ component: 'Select', searchable: true, searchResults: true });
                await type(await select(), 'fra');
                await pick('France');
                expect(optionRequests().at(-1)?.params).toEqual({ search: 'fra', page: 1 });
                expect(await form.written()).toBe('France');
            });

            it('loads the next page as the list reaches its end, and says how many records there are', async () => {
                const pages = [people, [{ value: '3', label: 'Cy' }]];
                form.answers(({ params }) => {
                    const page = Number(params?.page ?? 1);
                    return { current_page: page, last_page: 2, per_page: 2, total: 3, data: pages[page - 1] };
                });
                await form.field({ ...author, relationship: { titleAttribute: 'name', preload: true } });
                const input = await select();
                await press(input, 'ArrowDown');
                await get('option', 'Bao');
                await find({ text: 'Showing 2 of 3, type to search' });
                await press(input, 'ArrowDown');
                await press(input, 'ArrowDown');
                await get('option', 'Cy');
                expect(optionRequests().at(-1)?.params).toEqual({ page: 2 });
                expect(screen.queryByText(/Showing/)).toBeNull();
            });

            it('says that a search failed beside the options found before', async () => {
                form.answers(() => people);
                await form.field(author);
                const input = await select();
                await press(input, 'ArrowDown');
                await get('option', 'Ann');
                form.answers(() => Promise.reject(new Error('offline')));
                await type(input, 'B');
                await find({ text: "Couldn't load the options. Try again." });
                await get('option', 'Bao');
            });

            it("offers to create a record as the search's last option, but not without its form or room", async () => {
                const offered = async (field: object, value: unknown = null) => {
                    await form.field({ ...author, ...field }, value);
                    await type(await select(), 'Toong Hub');
                    await get('listbox');
                    await waitFor(() => expect(optionRequests().at(-1)?.params?.search).toBe('Toong Hub'));
                    const create = screen.queryByRole('option', { name: 'Create “Toong Hub”' });
                    await form.clear();
                    return create !== null;
                };
                expect(await offered({ createOptionForm: true })).toBe(true);
                expect(await offered({})).toBe(false);
                expect(await offered({ createOptionForm: true, multiple: true, maxItems: 1 }, ['1'])).toBe(false);
            });

            it('opens the create form on Enter, with the name the user typed, and chooses the record it saves', async () => {
                form.answers(({ url }) => (url.includes('/option-form') ? tag : []));
                await form.field({ ...author, multiple: true, createOptionForm: true }, []);
                const input = await select();
                await type(input, 'WebAssembly');
                await get('option', 'Create “WebAssembly”');
                await press(input, 'Enter');
                const dialog = within(await get('dialog', 'Create tag'));
                const typed = await dialog.findByRole<HTMLInputElement>('textbox', { name: /Name/ });
                await waitFor(() => expect(typed.value).toBe('WebAssembly'));
                const slug = dialog.getByRole<HTMLInputElement>('textbox', { name: /Slug/ });
                expect(slug.value, 'as if the user had typed the name in the form').toBe('webassembly');
                // The browser would submit a form inside the page's as the page's.
                expect(document.querySelector('form form')).toBeNull();
                await form.audit();
                await click(dialog.getByRole('button', { name: 'Create' }));
                const { method, path, data, options } = form.visits.at(-1)!;
                expect([method, path]).toEqual(['post', '/admin/posts/fields/title/option-form']);
                expect(data).toEqual({ name: 'WebAssembly', slug: 'webassembly', color: '' });
                options.onFlash?.({ option: { value: '9', label: 'WebAssembly' } } as never);
                await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                expect(await form.written()).toEqual(['9']);
            });

            it('waits for the create form on its heading, then goes to the first field left empty', async () => {
                const held = form.holds();
                await form.field({ ...author, multiple: true, createOptionForm: true }, []);
                const input = await select();
                await type(input, 'WebAssembly');
                await waitFor(() => expect(held).not.toEqual([]));
                for (const search of held.splice(0)) await search.answer([]);
                await get('option', 'Create “WebAssembly”');
                await press(input, 'Enter');
                await get('dialog');
                const heading = await get('heading', /^Create/);
                await waitFor(() => expect(document.activeElement).toBe(heading));
                await waitFor(() => expect(held.at(-1)?.url).toContain('/option-form'));
                await held.at(-1)!.answer(tag);
                const color = await within(await get('dialog')).findByRole('textbox', { name: 'Color' });
                await waitFor(() => expect(document.activeElement).toBe(color));
            });

            it("edits the chosen record in its resource's form, whose files and choices are its own", async () => {
                vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:photo');
                const city = { ...author, name: 'city_id', label: 'City', required: false };
                const photos = { component: 'FileUpload', name: 'photos', label: 'Photos', required: false };
                const venue = {
                    ...tag,
                    heading: 'Edit venue',
                    resource: 'venues',
                    resourceUrl: '/admin/venues',
                    form: { columns: {}, components: [city, { ...photos, image: true, multiple: true }] },
                    record: { city_id: '4', photos: ['venues/hub.jpg'] },
                    recordKey: 'toong-hub',
                    optionLabels: { city_id: 'Hanoi' },
                    fileUrls: { photos: { 'venues/hub.jpg': '/storage/venues/hub.jpg' } },
                };
                form.answers(({ url }) => {
                    if (url.includes('/option-form')) return venue;
                    return url.includes('/uploads') ? { token: 'tok' } : [];
                });
                await fieldOf({ ...author, editOptionForm: true }, held('7', 'Toong Hub'));
                await click(await get('button', 'Edit the record chosen for Title'));
                const dialog = within(await get('dialog', 'Edit venue'));
                const chosen = await dialog.findByRole<HTMLInputElement>('combobox', { name: 'City' });
                expect(chosen.value).toBe('Hanoi');
                await dialog.findByText('hub.jpg');
                expect(document.querySelector('[role=dialog] img')?.getAttribute('src')).toBe(
                    '/storage/venues/hub.jpg',
                );
                await press(chosen, 'ArrowDown');
                await waitFor(() =>
                    expect(optionRequests().at(-1)?.url).toBe('/admin/venues/fields/city_id/options?record=toong-hub'),
                );
                await chooseFiles(new File(['jpg'], 'door.jpg', { type: 'image/jpeg' }));
                await dialog.findByText('door.jpg');
                const upload = form.requests.find(({ url }) => url.includes('/uploads'))!;
                const { searchParams } = new URL(upload.url, location.href);
                expect(Object.fromEntries(searchParams)).toEqual({
                    resource: 'venues',
                    record: 'toong-hub',
                    field: 'photos',
                });
            });

            it('asks which value to keep once another save of the chosen record came first', async () => {
                const name = { component: 'TextInput', name: 'name', label: 'Name', required: true };
                const venue = {
                    ...tag,
                    heading: 'Edit venue',
                    resource: 'venues',
                    resourceUrl: '/admin/venues',
                    form: { columns: {}, components: [name] },
                    record: { name: 'Toong Hub', $version: '"v1"' },
                    recordKey: 'toong-hub',
                };
                form.answers(({ url }) => (url.includes('/option-form') ? venue : []));
                await fieldOf({ ...author, editOptionForm: true }, held('7', 'Toong Hub'));
                await click(await get('button', 'Edit the record chosen for Title'));
                const dialog = within(await get('dialog', 'Edit venue'));
                await type(await dialog.findByRole('textbox', { name: /Name/ }), 'Toong Tower');
                await click(dialog.getByRole('button', { name: 'Save changes' }));
                await waitFor(() => expect(form.visits).toHaveLength(1));
                const { method, data, options } = form.visits[0];
                expect([method, data, options.headers]).toEqual([
                    'patch',
                    { name: 'Toong Tower' },
                    { 'If-Match': '"v1"' },
                ]);
                const flash = { conflict: { theirs: { name: 'Toong Embassy' }, version: '"v2"' } };
                await options.onSuccess?.({ props: {}, flash } as never, {} as never);
                options.onFinish?.({} as never);
                const merge = within(await get('alertdialog', 'Someone else saved changes first'));
                merge.getByText('Toong Embassy');
                await form.audit();
                await click(merge.getByRole('button', { name: 'Save' }));
                await waitFor(() => expect(form.visits).toHaveLength(2));
                expect(form.visits[1].data).toEqual({ name: 'Toong Tower' });
                expect(form.visits[1].options.headers).toEqual({ 'If-Match': '"v2"' });
            });

            it('edits the chosen record from inside the field, and offers nothing on a read-only one', async () => {
                await fieldOf({ ...author, editOptionForm: true }, held('3', 'Toong Hub'));
                await get('button', 'Edit the record chosen for Title');
                await form.audit();
                await form.clear();
                const locked = { readOnly: true, createOptionForm: true, editOptionForm: true };
                await fieldOf({ ...author, ...locked }, held('3', 'Toong Hub'));
                expect((await select()).disabled).toBe(false);
                expect(screen.queryByRole('button', { name: /Title/ })).toBeNull();
            });
        });

        describe('whose options another field narrows', () => {
            const cities: Record<string, unknown> = {
                '1': [
                    { value: '10', label: 'Paris' },
                    { value: '11', label: 'Lyon' },
                ],
                '2': [{ value: '20', label: 'Berlin' }],
            };
            const country = {
                component: 'TextInput',
                name: 'country_id',
                label: 'Country',
                required: false,
                nullable: true,
            };
            const city = {
                component: 'Select',
                name: 'title',
                label: 'Title',
                required: false,
                nullable: true,
                optionsFrom: 'country_id',
            };
            const parents = () => optionRequests().map(({ params }) => params?.parent);
            const move = async (to: string) => type(await labelled('Country'), to);
            const show = (field: Field = city) =>
                form.show([country, field], { record: { country_id: '1', title: '10' } });

            it("loads the parent's options and drops a choice that a new parent doesn't offer", async () => {
                form.answers(({ params }) => cities[params?.parent as string] ?? []);
                await show();
                await waitFor(async () => expect(said(await select())).toContain('Paris'));
                expect(parents()).toEqual(['1']);
                await move('2');
                await waitFor(async () => expect(said(await select())).not.toContain('Paris'));
                expect(parents()).toEqual(['1', '2']);
                await click(await select());
                await pick('Berlin');
                expect(await form.written()).toBe('20');
                await move('');
                await waitFor(async () => expect(said(await select())).not.toContain('Berlin'));
                expect(await form.written()).toBeNull();
                expect(parents()).toEqual(['1', '2']);
            });

            it("waits for the parent to settle, and loads only the last one's", async () => {
                form.answers(({ params }) => cities[params?.parent as string] ?? []);
                await show();
                await waitFor(() => expect(parents()).toEqual(['1']));
                await move('2');
                await move('1');
                await move('2');
                await waitFor(() => expect(parents()).toEqual(['1', '2']));
                await waitFor(async () => expect(said(await select())).not.toContain('Paris'));
            });

            it("offers none of the last parent's options once a new parent's fail to load", async () => {
                form.answers(({ params }) =>
                    params?.parent === '2' ? Promise.reject(new Error('offline')) : cities[params?.parent as string],
                );
                await show();
                await waitFor(async () => expect(said(await select())).toContain('Paris'));
                await move('2');
                await get('alert');
                await click(await select());
                expect(screen.queryByRole('option', { name: 'Paris' })).toBeNull();
                expect(await form.written()).toBe('10');
            });

            it('loads the options of several parents for all their values, and none while one has no value', async () => {
                form.answers(({ params }) => {
                    const [building, floor] = params!.parent as string[];
                    return [{ value: `${building}-${floor}`, label: `Room ${floor}` }];
                });
                const building = { component: 'TextInput', name: 'building', label: 'Building', required: false };
                await form.show([building, country, { ...city, optionsFrom: ['building', 'country_id'] }], {
                    record: { building: '10', country_id: '2', title: '10-2' },
                });
                await waitFor(async () => expect(said(await select())).toContain('Room 2'));
                await move('');
                await waitFor(async () => expect(said(await select())).not.toContain('Room 2'));
                expect(parents()).toEqual([['10', '2']]);
                await move('3');
                await waitFor(() =>
                    expect(parents()).toEqual([
                        ['10', '2'],
                        ['10', '3'],
                    ]),
                );
            });

            it('narrows the options of each item by a field of the form around it', async () => {
                form.answers(({ params }) => cities[params?.parent as string] ?? []);
                const legs = {
                    component: 'Repeater',
                    name: 'legs',
                    label: 'Legs',
                    required: false,
                    children: [{ ...city, optionsFrom: '../country_id' }],
                };
                const all = () => screen.getAllByRole('combobox', { name: 'Title' });
                await form.show([country, legs], {
                    record: { country_id: '1', legs: [{ title: '10' }, { title: '11' }] },
                });
                await waitFor(() => expect(all().map(said)).toEqual(['Paris', 'Lyon']));
                await move('2');
                await waitFor(() => expect(all().map(said).join()).not.toMatch(/Paris|Lyon/));
                await click(all()[1]);
                await pick('Berlin');
                expect(await form.written('legs')).toEqual([{ title: null }, { title: '20' }]);
                await form.audit();
            });

            it('searches those of its value, and asks for the field while that is empty', async () => {
                form.answers(({ params }) => [{ value: '3', label: `The ${String(params?.parent)}` }]);
                await show({ ...city, searchable: true, searchResults: true });
                await select();
                expect(parents(), 'the search waits for the user').toEqual([]);
                await move('meetup');
                await type(await select(), 'Th');
                await pick('The meetup');
                expect(optionRequests().at(-1)?.params).toEqual({ parent: 'meetup', search: 'Th', page: 1 });
                expect(await form.written()).toBe('3');
                await move('');
                const input = await select();
                expect([input.disabled, input.placeholder]).toEqual([true, 'Choose Country first']);
                await form.audit();
            });
        });

        it('opens a tree of records, with the chosen one shown, and writes the one chosen in it', async () => {
            form.answers(() => [
                { value: '1', label: 'Engineering' },
                { value: '2', label: 'Rust', parent: '1' },
                { value: '3', label: 'Async', parent: '2' },
                { value: '4', label: 'Culture' },
            ]);
            const tree = { titleAttribute: 'name', preload: true, ignoreRecord: true };
            await fieldOf({ component: 'TreeSelect', nullable: true, relationship: tree }, held('2', 'Rust'));
            const trigger = await get('button', 'Title');
            expect(said(trigger)).toContain('Rust');
            await click(trigger);
            await get('tree', 'Title');
            // The branches above the chosen record start expanded, and the others collapsed.
            await get('treeitem', 'Rust');
            expect(screen.getAllByRole('treeitem')).toHaveLength(3);
            expect(screen.queryByRole('treeitem', { name: 'Async' })).toBeNull();
            expect(optionRequests().map(({ url }) => url)).toEqual(['/admin/posts/fields/title/options?record=1']);
            await form.audit();
            await click(await get('treeitem', 'Culture'));
            expect(await form.written()).toBe('4');
            const clear = await get('button', 'Clear');
            await focus(clear);
            await click(clear);
            expect(document.activeElement).toBe(trigger);
            expect(await form.written()).toBeNull();
        });

        describe('that chooses from a table', () => {
            const titles = ['Ownership in practice', 'Lifetimes in practice', 'Async traits'];
            const table = { ...author, required: true, searchable: true, tableSelect: true };
            const column = { component: 'TextColumn', sortable: false, searchable: false };

            // Two records a page. The select writes the posts' IDs, and the table tells its rows by their slugs.
            const answer = (params: Record<string, unknown> = {}) => {
                const page = Number(params.page ?? 1);
                const search = typeof params.search === 'string' ? params.search : '';
                const found = titles.filter((title) => title.includes(search));
                const shown = found.slice((page - 1) * 2, page * 2);
                return {
                    resource: {
                        ...posts,
                        recordRouteKeyName: 'slug',
                        table: {
                            ...posts.table,
                            columns: [
                                { ...column, name: 'title', label: 'Headline', searchable: true },
                                { ...column, name: 'author', label: 'Author' },
                            ],
                            filters: [],
                            recordActions: [],
                            toolbarActions: [],
                            headerActions: [],
                            searchable: true,
                            paginationPageOptions: [2],
                            maxSelectableRecords: 100,
                        },
                    },
                    records: {
                        data: shown.map((title) => ({
                            slug: title.toLowerCase().replaceAll(' ', '-'),
                            title,
                            author: 'Ada',
                            $cells: { author: { url: '/admin/staff/1' } },
                        })),
                        current_page: page,
                        from: 1,
                        to: shown.length,
                        per_page: 2,
                        last_page: Math.ceil(found.length / 2),
                        total: found.length,
                        links: [],
                    },
                    options: shown.map((title) => ({ value: String(titles.indexOf(title) + 1), label: title })),
                    query: { search, searchColumns: {}, sort: [], filters: {}, page, perPage: 2 },
                };
            };
            const open = async (field: object = {}, value: unknown = null) => {
                form.answers(({ url, params }) => (url.includes('/table') ? answer(params) : []));
                await form.field({ ...table, ...field }, value);
                await click(await get('button', 'Choose Title from a table'));
            };
            const row = async (title: string) => within((await get('rowheader', title)).closest('tr')!);
            const search = async (text: string) =>
                type(within(await get('dialog')).getByRole('textbox', { name: 'Search' }), text);

            it('writes the value of the row that the user clicks, and shows its label', async () => {
                await open();
                await get('dialog', 'Choose Title from a table');
                await click((await row(titles[1])).getByText(titles[1]));
                // A single choice replaces the one before.
                await click((await row(titles[0])).getByRole('checkbox'));
                expect(screen.queryByRole('checkbox', { name: 'Select page' })).toBeNull();
                await form.audit();
                await click(await get('button', 'Choose'));
                await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                expect((await select()).value).toBe(titles[0]);
                expect(form.requests.at(-1)?.url).toBe('/admin/posts/fields/title/table?record=1');
                expect(form.visits).toEqual([]);
                expect(await form.written()).toBe('1');
            });

            it('keeps the choices of a multiple select as the table moves on, up to its limit', async () => {
                await open({ multiple: true, maxItems: 2 }, []);
                await click((await row(titles[0])).getByRole('checkbox'));
                await search('traits');
                await click((await row(titles[2])).getByRole('checkbox'));
                await find({ text: '2 of 2 selected' });
                await search('Lifetimes');
                await click((await row(titles[1])).getByRole('checkbox'));
                await find({ text: '2 of 2 selected' });
                await click(await get('button', 'Choose'));
                expect(await form.written()).toEqual(['1', '3']);
            });

            it('links no cell away from the form, and changes nothing on Cancel', async () => {
                await open({}, '1');
                const chosen = await row(titles[0]);
                expect(chosen.getByRole('checkbox').getAttribute('aria-checked')).toBe('true');
                chosen.getByText('Ada');
                expect(chosen.queryByRole('link', { name: 'Ada' })).toBeNull();
                await click((await row(titles[1])).getByRole('checkbox'));
                await click(within(await get('dialog')).getByRole('button', { name: 'Cancel' }));
                await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                expect(await form.written()).toBe('1');
            });

            it("asks for the table of the type that a polymorphic relation's type field holds, where it has one", async () => {
                const kind = input('lead_type', 'Type');
                const lead = {
                    ...table,
                    relationship: undefined,
                    tableSelect: undefined,
                    name: 'lead_id',
                    label: 'Lead',
                    searchResults: true,
                    optionsFrom: 'lead_type',
                    typeModals: { post: { tableSelect: true } },
                };
                form.answers(({ url, params }) => (url.includes('/table') ? answer(params) : []));
                await form.show([kind, lead], { record: { lead_type: 'meetup', lead_id: null } });
                await get('combobox', 'Lead');
                expect(screen.queryByRole('button', { name: 'Choose Lead from a table' })).toBeNull();
                await type(await labelled('Type'), 'post');
                await click(await get('button', 'Choose Lead from a table'));
                await row(titles[0]);
                const { url, params } = form.requests.at(-1)!;
                expect([url, params?.parent]).toEqual(['/admin/posts/fields/lead_id/table?record=1', 'post']);
            });

            it('says that the table failed to load', async () => {
                form.answers(() => Promise.reject(new Error('offline')));
                await form.field(table);
                await click(await get('button', 'Choose Title from a table'));
                await find({ text: "Couldn't load the table. Try again." });
            });

            it('has no button where the select is locked or opens no table', async () => {
                for (const field of [{ readOnly: true }, { tableSelect: undefined }]) {
                    await form.field({ ...table, ...field });
                    await select();
                    expect(screen.queryByRole('button', { name: 'Choose Title from a table' })).toBeNull();
                    await form.clear();
                }
            });
        });
    });
}
