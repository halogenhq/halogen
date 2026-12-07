// @vitest-environment jsdom
import type { AnyComponent, FormStore, ResourceRecord, Translator } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { itemStore } from '@/components/fields/repeater';
import { FormRenderer } from '@/components/form-renderer';
import { useFormStore } from '@/lib/form-store';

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
        { component: 'TextInput', name: 'name', label: 'Name', required: true, default: 'New member' },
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
        const form = useFormStore([schema] as AnyComponent[], record ? 'edit' : 'create', record);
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

    it('moves, clones and deletes items', async () => {
        const store = await renderForm({ members: [ada, grace] });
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
                    { component: 'TextInput', name: 'name', label: 'Name', required: true },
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
        fireEvent.change(document.getElementById('members.0.handle')!, { target: { value: 'ada' } });
        fireEvent.change(name, { target: { value: 'Ada King' } });
        expect(store.current.values.members).toEqual([{ name: 'Ada King', handle: 'ada' }]);
    });

    it("validates an item's fields under their paths", async () => {
        const validate = vi.fn();
        const parent = { operation: 'create', errors: {}, validate } as unknown as FormStore;
        const t = ((key: string) => key) as Translator;
        const item = itemStore(parent, repeater.children as AnyComponent[], 'members.1', ada, false, t, () => {});
        const onValid = () => {};
        item.validate?.(['name', 'email'], onValid);
        expect(validate).toHaveBeenCalledWith(['members.1.name', 'members.1.email'], onValid);
    });

    it('locks its items on the View page', async () => {
        const store: { current?: FormStore } = {};
        function Form() {
            store.current = useFormStore([repeater] as AnyComponent[], 'view', { members: [ada] });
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
                    { component: 'TextInput', name: 'name', label: 'Name', required: true },
                    {
                        component: 'Select',
                        name: 'role',
                        label: 'Role',
                        required: false,
                        options: [
                            { value: 'photo', label: 'Photography' },
                            { value: 'edit', label: 'Editing' },
                        ],
                        disableOptionsWhenSelectedInSiblingRepeaterItems: true,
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
