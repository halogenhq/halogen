// @vitest-environment jsdom
import type { Component, FormStore, ResourceRecord, Translator } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { itemStore } from '@/components/fields/item-list';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';

afterEach(cleanup);

const repeater = {
    component: 'Repeater',
    name: 'members',
    label: 'Members',
    required: false,
    default: [],
    columns: {},
    itemLabel: 'name',
    maxItems: 3,
    cloneable: true,
    collapsible: true,
    children: [
        {
            component: 'TextInput',
            name: 'name',
            label: 'Name',
            required: true,
            default: 'New member',
        },
        { component: 'Toggle', name: 'lead', label: 'Lead', required: false },
        {
            component: 'TextInput',
            name: 'email',
            label: 'Email',
            required: false,
            visibleWhen: { op: 'isTrue', field: 'lead' },
        },
    ],
};

/**
 * Renders the form over its store with `errors` as the server's once the field's chunk has loaded, and keeps the latest
 * store in `store.current`.
 */
async function renderForm(
    record?: ResourceRecord,
    errors: Record<string, string> = {},
    schema: Record<string, unknown> = repeater,
) {
    const store: { current?: FormStore } = {};
    function Form() {
        const form = useFormStore({
            components: [schema] as Component[],
            operation: record ? 'edit' : 'create',
            record,
        });
        store.current = form;
        return <FormRenderer store={{ ...form, errors: { ...form.errors, ...errors } }} resourceUrl="/admin/teams" />;
    }
    render(<Form />);
    await screen.findAllByRole('group', { name: 'Members' });
    return store as { current: FormStore };
}

const ada = { name: 'Ada', lead: true, email: 'ada@example.com' };
const grace = { name: 'Grace', lead: false, email: '' };

describe('RepeaterField', () => {
    it('adds an item of its fields defaults, up to its max items', async () => {
        const store = await renderForm();
        const add = screen.getByRole('button', { name: 'Add to Members' });
        fireEvent.click(add);
        expect(store.current.values.members).toEqual([{ name: 'New member', lead: false, email: '' }]);
        expect(screen.getByRole('group', { name: 'New member' })).toBeDefined();
        fireEvent.click(add);
        fireEvent.click(add);
        expect(screen.queryByRole('button', { name: 'Add to Members' })).toBeNull();
    });

    it('writes each item through its own fields, whose ids and conditions are the items', async () => {
        const store = await renderForm({ members: [ada, grace] });
        const name = document.getElementById('members.1.name') as HTMLInputElement;
        expect(name.value).toBe('Grace');
        fireEvent.change(name, { target: { value: 'Grace Hopper' } });
        expect(store.current.values.members).toEqual([ada, { ...grace, name: 'Grace Hopper' }]);
        expect(document.getElementById('members.0.email')?.closest('[hidden]')).toBeNull();
        expect(document.getElementById('members.1.email')?.closest('[hidden]')).not.toBeNull();
    });

    it('moves an item by the keys on its handle, and announces each step', async () => {
        const store = await renderForm({ members: [ada, grace] });
        expect(screen.queryByRole('button', { name: 'Move Grace up' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder Grace' });
        expect(document.getElementById(handle.getAttribute('aria-describedby')!)?.textContent).toMatch(/^Press Space/);
        fireEvent.keyDown(handle, { key: ' ' });
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Picked up Grace, position 2 of 2.'));
        fireEvent.keyDown(handle, { key: 'ArrowUp' });
        expect(store.current.values.members).toEqual([ada, grace]);
        fireEvent.keyDown(handle, { key: ' ' });
        expect(store.current.values.members).toEqual([grace, ada]);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped Grace at position 1 of 2.'));
        expect((document.getElementById('members.0.name') as HTMLInputElement).value).toBe('Grace');
    });

    it('puts an item back on Escape', async () => {
        const store = await renderForm({ members: [ada, grace] });
        const handle = screen.getByRole('button', { name: 'Reorder Ada' });
        fireEvent.keyDown(handle, { key: 'Enter' });
        fireEvent.keyDown(handle, { key: 'End' });
        fireEvent.keyDown(handle, { key: 'Escape' });
        expect(store.current.values.members).toEqual([ada, grace]);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Moved Ada back to position 1 of 2.'));
    });

    it('moves, clones and deletes items with its buttons', async () => {
        const store = await renderForm({ members: [ada, grace] }, {}, { ...repeater, reorderableWithButtons: true });
        expect(screen.getByRole('button', { name: 'Move Ada up' }).hasAttribute('disabled')).toBe(true);
        fireEvent.click(screen.getByRole('button', { name: 'Move Grace up' }));
        expect(store.current.values.members).toEqual([grace, ada]);
        expect((document.getElementById('members.0.name') as HTMLInputElement).value).toBe('Grace');
        fireEvent.click(screen.getByRole('button', { name: 'Clone Ada' }));
        expect(store.current.values.members).toEqual([grace, ada, ada]);
        expect(screen.queryByRole('button', { name: /^Clone/ })).toBeNull();
        fireEvent.click(screen.getAllByRole('button', { name: 'Delete Ada' })[0]);
        expect(store.current.values.members).toEqual([grace, ada]);
    });

    it('shows an error under the field of the item it names, and expands that item', async () => {
        await renderForm(
            { members: [ada, grace] },
            { 'members.1.name': 'The name field is required.' },
            {
                ...repeater,
                collapsed: true,
            },
        );
        const invalid = screen.getByRole('group', { name: 'Grace' });
        expect(invalid.getAttribute('data-invalid')).toBe('true');
        const name = within(invalid).getByLabelText(/^Name/);
        expect(name.getAttribute('aria-invalid')).toBe('true');
        expect(name.getAttribute('aria-describedby')).toBe('members.1.name-error');
        expect(document.getElementById('members.1.name-error')?.textContent).toBe('The name field is required.');
        expect(within(invalid).getByRole('button', { name: 'Grace' }).getAttribute('aria-expanded')).toBe('true');

        const valid = screen.getByRole('group', { name: 'Ada' });
        expect(valid.getAttribute('data-invalid')).toBeNull();
        expect(within(valid).getByRole('button', { name: 'Ada' }).getAttribute('aria-expanded')).toBe('false');
        expect(document.getElementById('members.0.name')?.getAttribute('aria-invalid')).not.toBe('true');
    });

    it("draws an open item's toggle unfilled, as a disclosure rather than a pressed button", async () => {
        await renderForm({ members: [ada] });
        const toggle = within(screen.getByRole('group', { name: 'Ada' })).getByRole('button', { name: 'Ada' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(toggle.className.split(' ')).toContain('aria-expanded:bg-transparent');
        expect(toggle.className.split(' ')).not.toContain('aria-expanded:bg-muted');
    });

    it('names an item by its position while its label field is empty', async () => {
        await renderForm({ members: [{ ...grace, name: '' }] });
        expect(screen.getByRole('group', { name: 'Item 1' })).toBeDefined();
    });

    it("shows an entry's value from its item", async () => {
        await renderForm(
            { members: [{ ...ada, joined: '2026' }] },
            {},
            {
                ...repeater,
                children: [...repeater.children, { component: 'TextEntry', name: 'joined', label: 'Joined' }],
            },
        );
        expect((await screen.findByRole('group', { name: 'Joined' })).textContent).toContain('2026');
    });

    it("derives an item's value from another of its fields, until the user edits it", async () => {
        const store = await renderForm(
            undefined,
            {},
            {
                ...repeater,
                children: [
                    {
                        component: 'TextInput',
                        name: 'name',
                        label: 'Name',
                        required: true,
                    },
                    {
                        component: 'TextInput',
                        name: 'handle',
                        label: 'Handle',
                        required: true,
                        deriveFrom: { field: 'name', using: 'slug' },
                    },
                ],
            },
        );
        fireEvent.click(screen.getByRole('button', { name: 'Add to Members' }));
        const name = document.getElementById('members.0.name') as HTMLInputElement;
        fireEvent.change(name, { target: { value: 'Ada Lovelace' } });
        expect(store.current.values.members).toEqual([{ name: 'Ada Lovelace', handle: 'ada-lovelace' }]);
        fireEvent.change(document.getElementById('members.0.handle')!, {
            target: { value: 'ada' },
        });
        fireEvent.change(name, { target: { value: 'Ada King' } });
        expect(store.current.values.members).toEqual([{ name: 'Ada King', handle: 'ada' }]);
    });

    it("validates an item's fields under their paths", async () => {
        const validate = vi.fn();
        const { current } = await renderForm({ members: [grace, ada] });
        const parent = { ...current, validate };
        const t = ((key: string) => key) as Translator;
        const item = itemStore(parent, repeater.children as Component[], 'members.1', ada, false, t, () => {});
        const onValid = () => {};
        item.validate?.(['name', 'email'], onValid);
        expect(validate).toHaveBeenCalledWith(['members.1.name', 'members.1.email'], onValid);
    });

    it('locks its items on the View page', async () => {
        const store: { current?: FormStore } = {};
        function Form() {
            store.current = useFormStore({
                components: [repeater] as Component[],
                operation: 'view',
                record: { members: [ada] },
            });
            return <FormRenderer store={store.current} resourceUrl="/admin/teams" />;
        }
        render(<Form />);
        const [name] = await screen.findAllByRole('textbox', { name: 'Name' });
        expect(name?.getAttribute('aria-readonly')).toBe('true');
        expect(screen.queryByRole('button', { name: 'Add to Members' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Delete Ada' })).toBeNull();
    });

    it('shows what another item chose, but keeps it from being chosen', async () => {
        await renderForm(
            {
                members: [
                    { name: 'Ada', role: 'edit' },
                    { name: 'Grace', role: null },
                ],
            },
            {},
            {
                ...repeater,
                children: [
                    {
                        component: 'TextInput',
                        name: 'name',
                        label: 'Name',
                        required: true,
                    },
                    {
                        component: 'Select',
                        name: 'role',
                        label: 'Role',
                        required: false,
                        options: [
                            { value: 'photo', label: 'Photography' },
                            { value: 'edit', label: 'Editing' },
                        ],
                        distinctSiblingOptions: true,
                    },
                ],
            },
        );
        const grace = screen.getByRole('group', { name: 'Grace' });
        fireEvent.keyDown(await within(grace).findByRole('combobox', { name: 'Role' }), { key: 'ArrowDown' });
        expect((await screen.findByRole('option', { name: 'Editing' })).getAttribute('aria-disabled')).toBe('true');
        expect(screen.getByRole('option', { name: 'Photography' }).getAttribute('aria-disabled')).not.toBe('true');
    });
});

describe("RepeaterField's modes", () => {
    it('lays its items out as the rows of a table, under its columns', async () => {
        const store = await renderForm(
            { members: [ada, grace] },
            {},
            {
                ...repeater,
                table: [
                    { label: 'Name', required: true },
                    { label: 'Lead', alignment: 'center' },
                    { label: 'Email', hiddenHeaderLabel: true },
                ],
            },
        );
        const table = screen.getByRole('table');
        const headers = within(table).getAllByRole('columnheader');
        expect(headers.map((header) => header.textContent)).toEqual([
            'Order',
            'Name*required',
            'Lead',
            'Email',
            'Actions',
        ]);
        expect(within(table).getAllByRole('row')).toHaveLength(3);
        expect(screen.queryByRole('group', { name: 'Ada' })).toBeNull();
        const name = document.getElementById('members.1.name') as HTMLInputElement;
        expect(name.closest('td')).not.toBeNull();
        fireEvent.change(name, { target: { value: 'Grace Hopper' } });
        expect(store.current.values.members).toEqual([ada, { ...grace, name: 'Grace Hopper' }]);
        const handle = within(table).getByRole('button', {
            name: 'Reorder Grace Hopper',
        });
        fireEvent.keyDown(handle, { key: ' ' });
        fireEvent.keyDown(handle, { key: 'Home' });
        fireEvent.keyDown(handle, { key: 'Enter' });
        expect(store.current.values.members).toEqual([{ ...grace, name: 'Grace Hopper' }, ada]);
    });

    it('shows an item of a simple repeater as its one field, between its handle and buttons', async () => {
        const store = await renderForm(
            { members: [{ name: 'Ada' }, { name: 'Grace' }] },
            {},
            { ...repeater, simple: true, children: [repeater.children[0]] },
        );
        const item = screen.getByRole('group', { name: 'Grace' });
        expect(within(item).getByRole('button', { name: 'Reorder Grace' })).toBeDefined();
        fireEvent.click(within(item).getByRole('button', { name: 'Delete Grace' }));
        expect(store.current.values.members).toEqual([{ name: 'Ada' }]);
    });

    it('starts a new record with its default items, and never fewer than its min items', async () => {
        const store = await renderForm(undefined, {}, { ...repeater, defaultItems: 1, minItems: 2 });
        expect(store.current.values.members).toEqual([
            { name: 'New member', lead: false, email: '' },
            { name: 'New member', lead: false, email: '' },
        ]);
    });

    it('numbers its items, adds one between two, and aligns its add button', async () => {
        const store = await renderForm(
            { members: [ada, grace] },
            {},
            {
                ...repeater,
                maxItems: 4,
                itemNumbers: true,
                addBetween: true,
                addActionAlignment: 'end',
            },
        );
        expect(screen.getByRole('group', { name: '2. Grace' })).toBeDefined();
        expect(screen.queryByRole('button', { name: 'Insert after 2. Grace' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Insert after 1. Ada' }));
        expect(store.current.values.members).toEqual([ada, { name: 'New member', lead: false, email: '' }, grace]);
        expect(screen.getByRole('button', { name: 'Add to Members' }).className).toContain('justify-self-end');
    });

    it('names an item without its label yet by its number once, not twice (UX-067)', async () => {
        await renderForm(
            { members: [ada, { name: '', lead: false, email: '' }] },
            {},
            { ...repeater, itemNumbers: true },
        );
        expect(screen.getByRole('group', { name: '1. Ada' })).toBeDefined();
        expect(screen.getByRole('group', { name: 'Item 2' })).toBeDefined();
    });

    it('deletes an item once the user confirms', async () => {
        const store = await renderForm(
            { members: [ada, grace] },
            {},
            { ...repeater, requiresDeleteConfirmation: true },
        );
        fireEvent.click(screen.getByRole('button', { name: 'Delete Ada' }));
        const dialog = await screen.findByRole('alertdialog', {
            name: 'Delete Ada?',
        });
        expect(store.current.values.members).toEqual([ada, grace]);
        fireEvent.click(within(dialog).getByRole('button', { name: 'Delete Ada' }));
        expect(store.current.values.members).toEqual([grace]);
    });

    it("runs its extra item actions on the item's values", async () => {
        const store = await renderForm(
            { members: [{ ...ada, email: '' }, grace] },
            {},
            {
                ...repeater,
                extraItemActions: [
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
                ],
            },
        );
        const item = screen.getByRole('group', { name: 'Ada' });
        fireEvent.click(await within(item).findByRole('button', { name: 'Email from name' }));
        expect(store.current.values.members).toEqual([{ ...ada, email: 'Ada@example.com' }, grace]);
    });
});
