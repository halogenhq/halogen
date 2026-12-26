// @vitest-environment jsdom
import type { Component, FormStore, ResourceRecord } from '@halogenhq/core';
import { screen, within } from '@testing-library/svelte';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';
import { opened } from '@/test/form';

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

async function renderForm(
    record?: ResourceRecord,
    errors: Record<string, string> = {},
    schema: Record<string, unknown> = repeater,
) {
    const store: { current?: FormStore } = {};
    const Form = component(() => {
        store.current = useFormStore(() => ({
            components: [schema] as Component[],
            operation: record ? 'edit' : 'create',
            record,
            errors,
        }));
        return () => part(FormRenderer, { store: store.current!, resourceUrl: '/admin/teams' });
    });
    draw(() => part(Form));
    await screen.findAllByRole('group', { name: 'Members' });
    return opened(store.current!);
}

const ada = { name: 'Ada', lead: true, email: 'ada@example.com' };
describe('RepeaterField', () => {
    it('opens an item from a toggle that says so', async () => {
        await renderForm({ members: [ada] });
        const toggle = within(screen.getByRole('group', { name: 'Ada' })).getByRole('button', { name: 'Ada' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
    });

    it('locks its items on the View page', async () => {
        const Form = component(() => {
            const store = useFormStore(() => ({
                components: [repeater] as Component[],
                operation: 'view',
                record: { members: [ada] },
            }));
            return () => part(FormRenderer, { store, resourceUrl: '/admin/teams' });
        });
        draw(() => part(Form));
        const [name] = await screen.findAllByRole('group', { name: 'Name' });
        expect(name?.textContent).toContain('Ada');
        expect(screen.queryByRole('textbox')).toBeNull();
        expect(screen.queryByRole('button', { name: 'Add to Members' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Delete Ada' })).toBeNull();
    });
});
