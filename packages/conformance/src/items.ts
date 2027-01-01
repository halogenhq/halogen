import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it } from 'vitest';
import { formPage } from './form-page';
import { announced, click, find, focus, get, inVietnamese, press, said, sayVietnamese, type } from './harness';
import type { Mount } from './scene';

const text = { component: 'TextInput', required: false };

const repeater = {
    component: 'Repeater',
    label: 'Members',
    default: [],
    columns: {},
    itemLabel: 'name',
    maxItems: 3,
    cloneable: true,
    collapsible: true,
    children: [
        { ...text, name: 'name', label: 'Name', default: 'New member' },
        { component: 'Toggle', name: 'lead', label: 'Lead', required: false },
        { ...text, name: 'email', label: 'Email', visibleWhen: { op: 'isTrue', field: 'lead' } },
    ],
};
const ada = { name: 'Ada', lead: true, email: 'ada@example.com' };
const grace = { name: 'Grace', lead: false, email: '' };
const added = { name: 'New member', lead: false, email: '' };

const builder = {
    component: 'Builder',
    label: 'Content',
    default: [],
    maxItems: 3,
    cloneable: true,
    blocks: [
        {
            name: 'heading',
            label: 'Heading',
            columns: { sm: 2 },
            children: [
                { ...text, name: 'content', label: 'Text' },
                { ...text, name: 'level', label: 'Level', default: 'h2' },
                { ...text, name: 'anchor', label: 'Anchor', visibleWhen: { op: 'eq', field: 'level', value: 'h2' } },
            ],
        },
        {
            name: 'spacer',
            label: 'Spacer',
            columns: {},
            children: [{ ...text, name: 'height', label: 'Height', type: 'number', default: 16 }],
        },
    ],
};
const intro = { type: 'heading', data: { content: 'Intro', level: 'h2', anchor: 'intro' } };
const gap = { type: 'spacer', data: { height: 24 } };
const spacer = { type: 'spacer', data: { height: 16 } };

const item = async (name: string) => within(await get('group', name));
const chosenIn = async (block: string, name: string) =>
    (await (await item(block)).findByRole<HTMLInputElement>('combobox', { name })).value;
const button = (name: string) => screen.queryByRole('button', { name });
const push = async (name: string) => click(await get('button', name));
const warned = (text: string) => waitFor(() => expect(said(screen.getByRole('alert'))).toBe(text));
const isFocused = (element: () => Element) => waitFor(() => expect(document.activeElement).toBe(element()));

export type ItemsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each way that a user edits a list of items in a form: a repeater's, whose items share
// their fields, and a builder's, whose blocks each have a type. A test reads the list as the form's save sends it, and
// fails as `runCorpus`'s do, on a console error or an axe violation.
export function runItems({ mount }: ItemsOptions): void {
    describe('a list of items', { timeout: 20_000 }, () => {
        const form = formPage(mount);

        describe('of a repeater', () => {
            const show = (value: unknown = [ada, grace], field: object = {}) =>
                form.field({ ...repeater, ...field }, value);
            const nameOf = async (label: string) => (await item(label)).getByLabelText<HTMLInputElement>('Name');

            it("adds an item of its fields' defaults, up to its max items", async () => {
                await show([]);
                await push('Add to Members');
                await item('New member');
                expect(await form.written()).toEqual([added]);
                await push('Add to Members');
                await push('Add to Members');
                expect(button('Add to Members')).toBeNull();
                await form.audit();
            });

            it('names the choices that an added item starts with, and one added to a list of its own', async () => {
                const select = { component: 'Select', required: false, searchResults: true };
                const stops = {
                    component: 'Repeater',
                    name: 'stops',
                    label: 'Stops',
                    default: [],
                    columns: {},
                    children: [{ ...select, name: 'zone', label: 'Zone', default: 'hue' }],
                };
                const children = [
                    { ...text, name: 'name', label: 'Name', default: 'Day one' },
                    { ...select, name: 'city', label: 'City', default: 'han' },
                    stops,
                ];
                const optionLabels = {
                    'title.city': [{ value: 'han', label: 'Hanoi' }],
                    'title.stops.zone': [{ value: 'hue', label: 'Hue' }],
                };
                await form.field({ ...repeater, children }, [], { props: { page: { optionLabels } } });
                await push('Add to Members');
                expect(await chosenIn('Day one', 'City')).toBe('Hanoi');
                await push('Add to Stops');
                expect((await get<HTMLInputElement>('combobox', 'Zone')).value).toBe('Hue');
                await form.audit();
            });

            it('writes each item through its own fields, whose conditions are the item’s', async () => {
                await show();
                expect((await item('Ada')).getByLabelText('Email')).toBeTruthy();
                expect((await item('Grace')).queryByRole('textbox', { name: 'Email' })).toBeNull();
                await type(await nameOf('Grace'), 'Grace Hopper');
                expect(await form.written()).toEqual([ada, { ...grace, name: 'Grace Hopper' }]);
                await form.audit();
            });

            it('reads the form around an item in the conditions of its fields and layouts', async () => {
                const isOnline = { op: 'isTrue', field: '../online' };
                const child = { ...text, name: 'link', label: 'Link', visibleWhen: isOnline };
                const seats = {
                    component: 'Section',
                    heading: 'Seats',
                    hiddenWhen: isOnline,
                    children: [] as object[],
                };
                seats.children.push({ ...text, name: 'seats', label: 'Seats' });
                await form.show(
                    [
                        { component: 'Toggle', name: 'online', label: 'Online', required: false },
                        { ...repeater, name: 'members', children: [repeater.children[0], child, seats] },
                    ],
                    { record: { online: false, members: [{ name: 'Ada' }] } },
                );
                const shown = async () => {
                    const { queryByRole } = await item('Ada');
                    return ['Link', 'Seats'].map((name) => queryByRole('textbox', { name }) !== null);
                };
                expect(await shown()).toEqual([false, true]);
                await click(await get('switch', 'Online'));
                await waitFor(async () => expect(await shown()).toEqual([true, false]));
                await form.audit();
            });

            it('moves an item by the keys on its handle, and announces each step', async () => {
                await show([ada, grace], { withoutReorderingButtons: true });
                expect(button('Move Grace up')).toBeNull();
                const handle = await get('button', 'Reorder Grace');
                await press(handle, ' ');
                await warned('Picked up Grace, position 2 of 2');
                await press(handle, 'ArrowUp');
                await press(handle, ' ');
                await warned('Dropped Grace at position 1 of 2');
                expect(await form.written()).toEqual([grace, ada]);
            });

            it('puts an item back on Escape', async () => {
                await show();
                const handle = await get('button', 'Reorder Ada');
                await press(handle, 'Enter');
                await press(handle, 'End');
                await press(handle, 'Escape');
                await warned('Moved Ada back to position 1 of 2');
                expect(await form.written()).toEqual([ada, grace]);
            });

            it('moves, clones and deletes items with its buttons', async () => {
                await show();
                expect((await get('button', 'Move Ada up')).getAttribute('aria-disabled')).toBe('true');
                focus(await get('button', 'Move Grace up'));
                await click(document.activeElement!);
                await warned('Dropped Grace at position 1 of 2');
                await isFocused(() => screen.getByRole('button', { name: 'Move Grace up' }));
                await push('Duplicate Ada');
                expect(await form.written()).toEqual([grace, ada, ada]);
                expect(button('Duplicate Ada')).toBeNull();
                await click((await screen.findAllByRole('button', { name: 'Delete Ada' }))[0]);
                expect(await form.written()).toEqual([grace, ada]);
                await form.audit();
            });

            it('focuses an added item, then what is left after a delete, and puts the item back', async () => {
                await show();
                await push('Add to Members');
                await isFocused(() => within(screen.getByRole('group', { name: 'New member' })).getByLabelText('Name'));
                await push('Delete Ada');
                await isFocused(() => screen.getByRole('button', { name: 'Reorder Grace' }));
                await find({ text: 'Deleted Ada' });
                await push('Undo');
                await isFocused(() => within(screen.getByRole('group', { name: 'Ada' })).getByLabelText('Name'));
                expect(await form.written()).toEqual([ada, grace, added]);
                for (const name of ['New member', 'Grace', 'Ada']) await push(`Delete ${name}`);
                await isFocused(() => screen.getByRole('button', { name: 'Add to Members' }));
            });

            it('shows and announces the items that a hook adds and removes, and moves the focus for none', async () => {
                await show([ada, { ...grace, name: '' }, grace], { collapsed: true, maxItems: 5 });
                const toggle = await get('button', 'Ada');
                await focus(toggle);
                await form.set({ 'title.2.name': 'Linus' }, { title: [0, 2, null] });
                await waitFor(() =>
                    expect(announced()).toContain('1 item added to Members. 1 item removed from Members'),
                );
                expect(document.activeElement).toBe(toggle);
                expect((await item('Linus')).getByLabelText<HTMLInputElement>('Name').value).toBe('Linus');
                expect((await get('button', 'Grace')).getAttribute('aria-expanded')).toBe('false');
                expect(await form.written()).toEqual([ada, grace, { ...added, name: 'Linus' }]);
                await form.audit();
            });

            it('takes the focus to the next item once a hook removes the one that holds it', async () => {
                await show([ada, grace]);
                await focus(await nameOf('Ada'));
                await form.set({}, { title: [1] });
                await isFocused(() => screen.getByRole('button', { name: 'Reorder Grace' }));
                await focus(await nameOf('Grace'));
                await form.set({}, { title: [] });
                await isFocused(() => screen.getByRole('button', { name: 'Add to Members' }));
                expect(await form.written()).toEqual([]);
            });

            it('shows an error under the field of the item that it names, and expands that item', async () => {
                await show([ada, grace], { collapsed: true });
                await form.refused({ 'title.1.name': 'The name field is required.' });
                const invalid = await item('Grace');
                await waitFor(() =>
                    expect(invalid.getByRole('button', { name: 'Grace' }).getAttribute('aria-expanded')).toBe('true'),
                );
                invalid.getByText('The name field is required.');
                expect(invalid.getByLabelText('Name').getAttribute('aria-invalid')).toBe('true');
                const valid = await item('Ada');
                expect(valid.getByRole('button', { name: 'Ada' }).getAttribute('aria-expanded')).toBe('false');
                await form.audit();
            });

            it('hides what an item holds from the toggle that names it, and shows it again', async () => {
                await show([ada]);
                const toggle = await get('button', 'Ada');
                expect(toggle.getAttribute('aria-expanded')).toBe('true');
                await click(toggle);
                expect(toggle.getAttribute('aria-expanded')).toBe('false');
                await waitFor(() => expect(screen.queryByRole('textbox', { name: 'Name' })).toBeNull());
                await click(toggle);
                expect((await get<HTMLInputElement>('textbox', 'Name')).value).toBe('Ada');
                expect(await form.written()).toEqual([ada]);
            });

            it('folds every item at once, and opens them again', async () => {
                await show([ada, grace, added], { maxItems: 4 });
                const open = () =>
                    ['Ada', 'Grace', 'New member'].map(
                        (name) => screen.getByRole('button', { name }).getAttribute('aria-expanded') === 'true',
                    );
                await push('Collapse all');
                await waitFor(() => expect(open()).toEqual([false, false, false]));
                await push('Grace');
                await push('Collapse all');
                await waitFor(() => expect(open()).toEqual([false, false, false]));
                await push('Expand all');
                await waitFor(() => expect(open()).toEqual([true, true, true]));
                await push('Collapse all');
                await push('Duplicate Ada');
                // An item that the user adds starts open.
                await waitFor(() =>
                    expect(
                        screen
                            .getAllByRole('button', { name: 'Ada' })
                            .map((toggle) => toggle.getAttribute('aria-expanded')),
                    ).toEqual(['false', 'true']),
                );
                expect(await form.written()).toEqual([ada, ada, grace, added]);
                await form.audit();
            });

            it('offers to fold all only where two items or more fold', async () => {
                await show([ada]);
                await get('button', 'Ada');
                expect(button('Collapse all')).toBeNull();
                await form.clear();
                await show([ada, grace], { collapsible: false });
                await get('group', 'Ada');
                expect(button('Collapse all')).toBeNull();
            });

            it('names an item by its position while its label field is empty', async () => {
                await show([{ ...grace, name: '' }]);
                await item('Item 1');
            });

            it("shows an entry's value from its item", async () => {
                const joined = { component: 'TextEntry', name: 'joined', label: 'Joined' };
                await show([{ ...ada, joined: '2026' }], { children: [...repeater.children, joined] });
                expect(said(await get('group', 'Joined'))).toContain('2026');
            });

            it("derives an item's value from another of its fields, until the user edits it", async () => {
                const handle = {
                    ...text,
                    name: 'handle',
                    label: 'Handle',
                    deriveFrom: { field: 'name', using: 'slug' },
                };
                await form.show([
                    {
                        ...repeater,
                        name: 'title',
                        required: false,
                        children: [{ ...text, name: 'name', label: 'Name' }, handle],
                    },
                ]);
                await push('Add to Members');
                const field = (label: string) => screen.findByLabelText<HTMLInputElement>(label);
                await type(await field('Name'), 'Ada Lovelace');
                expect((await field('Handle')).value).toBe('ada-lovelace');
                await type(await field('Handle'), 'ada');
                await type(await field('Name'), 'Ada King');
                expect(await form.written()).toEqual([{ name: 'Ada King', handle: 'ada' }]);
            });

            it('shows what another item chose, but keeps it from being chosen', async () => {
                const role = {
                    component: 'Select',
                    name: 'role',
                    label: 'Role',
                    required: false,
                    options: [
                        { value: 'photo', label: 'Photography' },
                        { value: 'edit', label: 'Editing' },
                    ],
                    distinctSiblingOptions: true,
                };
                const staff = [
                    { name: 'Ada', role: 'edit' },
                    { name: 'Grace', role: null },
                ];
                await show(staff, { children: [repeater.children[0], role] });
                const select = await (await item('Grace')).findByRole('combobox', { name: 'Role' });
                await press(select, 'ArrowDown');
                expect((await get('option', 'Editing')).getAttribute('aria-disabled')).toBe('true');
                expect((await get('option', 'Photography')).getAttribute('aria-disabled')).not.toBe('true');
            });

            it('lays its items out as the rows of a table, under its columns', async () => {
                const table = [
                    { label: 'Name' },
                    { label: 'Lead', alignment: 'center' },
                    { label: 'Email', hiddenHeaderLabel: true },
                ];
                await show([ada, grace], { table });
                const rows = within(await get('table'));
                expect(rows.getAllByRole('columnheader').map(said)).toEqual([
                    'Order',
                    'Name',
                    'Lead',
                    'Email',
                    'Actions',
                ]);
                expect(rows.getAllByRole('row')).toHaveLength(3);
                await type(rows.getAllByRole('textbox', { name: 'Name' })[1], 'Grace Hopper');
                const handle = rows.getByRole('button', { name: 'Reorder Grace Hopper' });
                await press(handle, ' ');
                await press(handle, 'Home');
                await press(handle, 'Enter');
                expect(await form.written()).toEqual([{ ...grace, name: 'Grace Hopper' }, ada]);
                await form.audit();
                await push('Open actions for Ada');
                expect((await get('menuitem', 'Move down')).getAttribute('aria-disabled')).toBe('true');
                await click(await get('menuitem', 'Move up'));
                const menu = await get('button', 'Open actions for Ada');
                await waitFor(() => expect(document.activeElement).toBe(menu));
                expect(await form.written()).toEqual([ada, { ...grace, name: 'Grace Hopper' }]);
            });

            it("gives the buttons of a row their room out of the table's columns", async () => {
                const extraItemActions = [
                    {
                        name: 'clear-email',
                        label: 'Clear email',
                        requiresConfirmation: false,
                        transform: { type: 'set', field: 'email', value: '' },
                    },
                ];
                await show([ada, grace], { table: [{ label: 'Name' }, { label: 'Email' }], extraItemActions });
                const { style } = await get('columnheader', 'Name');
                expect(style.minWidth).toBe('calc(var(--spacing) * 32)');
            });

            it('shows an item of a simple repeater as its one field, between its handle and buttons', async () => {
                const simple = { simple: true, children: [repeater.children[0]] };
                await show([{ name: 'Ada' }, { name: 'Grace' }], simple);
                const last = await item('Grace');
                last.getByRole('button', { name: 'Reorder Grace' });
                await click(last.getByRole('button', { name: 'Delete Grace' }));
                expect(await form.written()).toEqual([{ name: 'Ada' }]);
            });

            it('starts a new record with its default items, and never fewer than its min items', async () => {
                await form.show([{ ...repeater, name: 'title', required: false, defaultItems: 1, minItems: 2 }]);
                expect(await form.written()).toEqual([added, added]);
            });

            it('numbers its items, one without its label by its number once, and adds one between two', async () => {
                await show([ada, { ...grace, name: '' }], { maxItems: 4, itemNumbers: true, addBetween: true });
                await item('1. Ada');
                await item('Item 2');
                expect(button('Insert after Item 2')).toBeNull();
                await push('Insert after 1. Ada');
                expect(await form.written()).toEqual([ada, added, { ...grace, name: '' }]);
            });

            it('deletes an item once the user confirms', async () => {
                await show([ada, grace], { requiresDeleteConfirmation: true });
                await push('Delete Ada');
                const dialog = within(await get('alertdialog', 'Delete Ada?'));
                await form.audit();
                await click(dialog.getByRole('button', { name: 'Delete Ada' }));
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                expect(await form.written()).toEqual([grace]);
            });

            it("runs its extra item actions on the item's values", async () => {
                const extraItemActions = [
                    {
                        name: 'email-from-name',
                        label: 'Email from name',
                        requiresConfirmation: false,
                        transform: {
                            type: 'set',
                            field: 'email',
                            from: 'name',
                            using: { template: '{name}@example.com' },
                        },
                    },
                ];
                await show([{ ...ada, email: '' }, grace], { extraItemActions });
                await click(await (await item('Ada')).findByRole('button', { name: 'Email from name' }));
                expect(await form.written()).toEqual([{ ...ada, email: 'Ada@example.com' }, grace]);
            });
        });

        describe('of a builder', () => {
            const show = (value: unknown = [intro, gap], field: object = {}) =>
                form.field({ ...builder, ...field }, value);
            const pick = async (block: string) => {
                await push('Add to Content');
                await click(await get('menuitem', block));
            };

            it("adds a block of the type picked from its menu, with its fields' defaults", async () => {
                await show([]);
                await pick('Spacer');
                await item('Spacer 1');
                expect(await form.written()).toEqual([spacer]);
                await form.audit();
            });

            it('writes each block through the fields of its type, whose conditions are the block’s', async () => {
                await show([intro, { type: 'heading', data: { content: 'Usage', level: 'h3' } }]);
                const usage = await item('Heading 2');
                await type(usage.getByLabelText('Text'), 'How to');
                expect(usage.queryByRole('textbox', { name: 'Anchor' })).toBeNull();
                (await item('Heading 1')).getByRole('textbox', { name: 'Anchor' });
                expect(await form.written()).toEqual([
                    intro,
                    { type: 'heading', data: { content: 'How to', level: 'h3', anchor: '' } },
                ]);
            });

            it('moves a block by the keys on its handle, and announces where it lands', async () => {
                await show([intro, gap], { withoutReorderingButtons: true });
                expect(button('Move Spacer 2 up')).toBeNull();
                const handle = await get('button', 'Reorder Spacer 2');
                await press(handle, ' ');
                await press(handle, 'ArrowUp');
                await press(handle, ' ');
                await warned('Dropped Spacer 2 at position 1 of 2');
                expect(await form.written()).toEqual([gap, intro]);
            });

            it('moves, clones and deletes blocks with its buttons, up to its max items', async () => {
                await show();
                await push('Move Spacer 2 up');
                await push('Duplicate Heading 2');
                expect(await form.written()).toEqual([gap, intro, intro]);
                expect(button('Add to Content')).toBeNull();
                await push('Delete Spacer 1');
                expect(await form.written()).toEqual([intro, intro]);
            });

            it('folds every block at once, and opens them again', async () => {
                await show([intro, gap], { collapsible: true });
                const open = () =>
                    ['Heading 1', 'Spacer 2'].map((name) =>
                        screen.getByRole('button', { name }).getAttribute('aria-expanded'),
                    );
                await push('Collapse all');
                await waitFor(() => expect(open()).toEqual(['false', 'false']));
                await push('Expand all');
                await waitFor(() => expect(open()).toEqual(['true', 'true']));
            });

            it('adds a block between two, and deletes one once the user confirms', async () => {
                await show([intro, gap], { addBetween: true, requiresDeleteConfirmation: true });
                await push('Insert after Heading 1');
                await click(await get('menuitem', 'Spacer'));
                expect(await form.written()).toEqual([intro, spacer, gap]);
                await push('Delete Heading 1');
                const dialog = within(await get('alertdialog', 'Delete Heading 1?'));
                await click(dialog.getByRole('button', { name: 'Delete Heading 1' }));
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                expect(await form.written()).toEqual([spacer, gap]);
            });

            it('shows an error under the field that it names, and one of a block of no declared type on it', async () => {
                await show([intro, gap, { type: 'quote', data: {} }]);
                await form.refused({
                    'title.1.data.height': 'The height field is required.',
                    'title.2': 'Item 3 is invalid.',
                });
                const invalid = await item('Spacer 2');
                await invalid.findByText('The height field is required.');
                expect(invalid.getByLabelText('Height').getAttribute('aria-invalid')).toBe('true');
                const unknown = await item('quote 3');
                unknown.getByText('Item 3 is invalid.');
                expect(unknown.queryByRole('textbox')).toBeNull();
            });

            it('offers the types of block by group, and no more of a type than it takes', async () => {
                const blocks = [
                    { ...builder.blocks[0], icon: 'heading-1', group: 'Text' },
                    { ...builder.blocks[1], icon: 'space', maxItems: 1 },
                ];
                await show([gap], { blocks });
                await push('Add to Content');
                expect((await get('menuitem', 'Heading')).getAttribute('aria-disabled')).not.toBe('true');
                await find({ text: 'Text' });
                expect((await get('menuitem', 'Spacer')).getAttribute('aria-disabled')).toBe('true');
                expect(button('Duplicate Spacer 1')).toBeNull();
            });

            it('filters the types of block as the user types into a searchable picker', async () => {
                await show([], { searchable: true });
                await push('Add to Content');
                await type(await get('combobox', 'Search the blocks'), 'spa');
                expect(screen.getAllByRole('option').map(said)).toEqual(['Spacer']);
                await form.audit();
                await click(await get('option', 'Spacer'));
                expect(await form.written()).toEqual([spacer]);
            });

            it("says how many types of block the search leaves in the panel's language", async () => {
                await form.field({ ...builder, searchable: true }, [], { props: { page: inVietnamese } });
                await push(sayVietnamese('forms.fields.repeater.add', { label: 'Content' }));
                const search = await get('combobox', sayVietnamese('forms.fields.builder.search'));
                await type(search, 'spa');
                await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
                await type(search, 'zz');
                const empty = sayVietnamese('forms.fields.builder.empty');
                await waitFor(() => expect(announced()).toContain(empty), { timeout: 3000 });
            });

            it("heads a block with its type's icon when told", async () => {
                const blocks = [builder.blocks[0], { ...builder.blocks[1], icon: 'space' }];
                const headed = async (field: object) => {
                    await show([gap], { blocks, withoutReorderingButtons: true, ...field });
                    const heading = (await item('Spacer 1')).getByText(/^Spacer/).closest('legend, button, h3, div')!;
                    const icons = heading.querySelectorAll('svg').length;
                    await form.clear();
                    return icons;
                };
                expect(await headed({ blockIcons: true })).toBeGreaterThan(await headed({}));
            });

            it("shows the record that each block chose, and searches a block's records at its path", async () => {
                form.answers(() => [{ value: '9', label: 'Async in practice' }]);
                const story = {
                    name: 'story',
                    label: 'Story',
                    columns: {},
                    children: [
                        {
                            component: 'Select',
                            name: 'post_id',
                            label: 'Post',
                            required: false,
                            relationship: { titleAttribute: 'title', preload: true },
                        },
                    ],
                };
                const chosen = [
                    { value: '7', label: 'Lifetimes, explained' },
                    { value: '9', label: 'Async in practice' },
                ];
                await form.field(
                    { ...builder, blocks: [story] },
                    [
                        { type: 'story', data: { post_id: 9 } },
                        { type: 'story', data: { post_id: 7 } },
                    ],
                    { props: { page: { optionLabels: { 'title.story.post_id': chosen } } } },
                );
                expect(await chosenIn('Story 1', 'Post')).toBe('Async in practice');
                expect(await chosenIn('Story 2', 'Post')).toBe('Lifetimes, explained');
                await waitFor(() =>
                    expect(form.requests.map(({ url }) => url)).toContain(
                        '/admin/posts/fields/title.story.post_id/options?record=1',
                    ),
                );
            });

            it("shows the record that a block's polymorphic relation chose of its type, and searches that type", async () => {
                const types = [
                    { value: 'post', label: 'Post' },
                    { value: 'meetup', label: 'Meetup' },
                ];
                const select = { component: 'Select', required: false, nullable: true };
                const feature = {
                    name: 'feature',
                    label: 'Feature',
                    columns: {},
                    children: [
                        {
                            component: 'FusedGroup',
                            label: 'Lead',
                            columns: {},
                            children: [
                                { ...select, name: 'lead_type', label: 'Lead type', options: types },
                                {
                                    ...select,
                                    name: 'lead_id',
                                    label: 'Lead',
                                    searchable: true,
                                    searchResults: true,
                                    optionsFrom: 'lead_type',
                                },
                            ],
                        },
                    ],
                };
                // A post and a meetup share the key 3.
                const leads = [
                    { value: '3', label: 'Rust 2027', parent: 'post' },
                    { value: '3', label: 'Rust Hanoi #12', parent: 'meetup' },
                ];
                await form.field(
                    { ...builder, blocks: [feature] },
                    [
                        { type: 'feature', data: { lead_type: 'post', lead_id: 3 } },
                        { type: 'feature', data: { lead_type: 'meetup', lead_id: 3 } },
                    ],
                    { props: { page: { optionLabels: { 'title.feature.lead_id': leads } } } },
                );
                expect(await chosenIn('Feature 1', 'Lead')).toBe('Rust 2027');
                expect(await chosenIn('Feature 2', 'Lead')).toBe('Rust Hanoi #12');
                await click((await item('Feature 2')).getByRole('combobox', { name: 'Lead' }));
                await waitFor(() =>
                    expect(form.requests.map(({ url, params }) => [url, params?.parent])).toContainEqual([
                        '/admin/posts/fields/title.feature.lead_id/options?record=1',
                        'meetup',
                    ]),
                );
            });

            it("shows a block's values until the user edits it, and a new block's form at once", async () => {
                await show([gap], { blockPreviews: true });
                const block = await item('Spacer 1');
                await block.findByText('24');
                expect(block.queryByRole('spinbutton', { name: 'Height' })).toBeNull();
                await push('Edit Spacer 1');
                await block.findByRole('spinbutton', { name: 'Height' });
                await pick('Heading');
                await get('textbox', 'Text');
            });
        });
    });
}
