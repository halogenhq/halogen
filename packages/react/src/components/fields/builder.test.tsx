// @vitest-environment jsdom
import type { AnyComponent, FormStore, ResourceRecord } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormRenderer } from '@/components/form-renderer';
import { useFormStore } from '@/lib/form-store';

afterEach(cleanup);

const builder = {
    component: 'Builder',
    name: 'content',
    label: 'Content',
    required: false,
    default: [],
    maxItems: 3,
    cloneable: true,
    blocks: [
        {
            name: 'heading',
            label: 'Heading',
            columns: { sm: 2 },
            children: [
                { component: 'TextInput', name: 'content', label: 'Text', required: true },
                { component: 'TextInput', name: 'level', label: 'Level', required: false, default: 'h2' },
                {
                    component: 'TextInput',
                    name: 'anchor',
                    label: 'Anchor',
                    required: false,
                    visibleWhen: { op: 'eq', field: 'level', value: 'h2' },
                },
            ],
        },
        {
            name: 'spacer',
            label: 'Spacer',
            columns: {},
            children: [
                {
                    component: 'TextInput',
                    name: 'height',
                    label: 'Height',
                    required: true,
                    type: 'number',
                    default: 16,
                },
            ],
        },
    ],
};

/**
 * Renders the form over its store with `errors` as the server's once the field's chunk has loaded, and keeps the latest
 * store in `store.current`.
 */
async function renderForm(record?: ResourceRecord, errors: Record<string, string> = {}) {
    const store: { current?: FormStore } = {};
    function Form() {
        const form = useFormStore([builder] as AnyComponent[], record ? 'edit' : 'create', record);
        store.current = form;
        return <FormRenderer store={{ ...form, errors: { ...form.errors, ...errors } }} resourceUrl="/admin/pages" />;
    }
    render(<Form />);
    await screen.findAllByRole('group', { name: 'Content' });
    return store as { current: FormStore };
}

const intro = { type: 'heading', data: { content: 'Intro', level: 'h2', anchor: 'intro' } };
const gap = { type: 'spacer', data: { height: 24 } };

describe('BuilderField', () => {
    it('adds a block of the type picked from its menu, with its fields defaults', async () => {
        const store = await renderForm();
        fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        fireEvent.click(await screen.findByRole('menuitem', { name: 'Spacer' }));
        expect(store.current.values.content).toEqual([{ type: 'spacer', data: { height: 16 } }]);
        expect(screen.getByRole('group', { name: 'Spacer 1' })).toBeDefined();
    });

    it('writes each block through the fields of its type, whose ids and conditions are the blocks', async () => {
        const store = await renderForm({
            content: [intro, { type: 'heading', data: { content: 'Usage', level: 'h3' } }],
        });
        expect(store.current.values.content).toEqual([
            intro,
            { type: 'heading', data: { content: 'Usage', level: 'h3', anchor: '' } },
        ]);
        const text = document.getElementById('content.1.data.content') as HTMLInputElement;
        expect(text.value).toBe('Usage');
        fireEvent.change(text, { target: { value: 'How to' } });
        expect((store.current.values.content as unknown[])[1]).toEqual({
            type: 'heading',
            data: { content: 'How to', level: 'h3', anchor: '' },
        });
        expect(document.getElementById('content.0.data.anchor')?.closest('[hidden]')).toBeNull();
        expect(document.getElementById('content.1.data.anchor')?.closest('[hidden]')).not.toBeNull();
    });

    it('moves, clones and deletes blocks, up to its max items', async () => {
        const store = await renderForm({ content: [intro, gap] });
        fireEvent.click(screen.getByRole('button', { name: 'Move Spacer 2 up' }));
        expect(store.current.values.content).toEqual([gap, intro]);
        fireEvent.click(screen.getByRole('button', { name: 'Clone Heading 2' }));
        expect(store.current.values.content).toEqual([gap, intro, intro]);
        expect(screen.queryByRole('button', { name: 'Add to Content' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Delete Spacer 1' }));
        expect(store.current.values.content).toEqual([intro, intro]);
    });

    it('shows an error under the field of the block it names, and one of a block of no declared type on it', async () => {
        await renderForm(
            { content: [intro, gap, { type: 'quote', data: {} }] },
            { 'content.1.data.height': 'The height field is required.', 'content.2': 'Item 3 is invalid.' },
        );
        const invalid = screen.getByRole('group', { name: 'Spacer 2' });
        expect(invalid.getAttribute('data-invalid')).toBe('true');
        const height = within(invalid).getByLabelText(/^Height/);
        expect(height.getAttribute('aria-describedby')).toBe('content.1.data.height-error');
        expect(screen.getByRole('group', { name: 'Heading 1' }).getAttribute('data-invalid')).toBeNull();
        const unknown = screen.getByRole('group', { name: 'quote 3' });
        expect(within(unknown).getByText('Item 3 is invalid.')).toBeDefined();
        expect(within(unknown).queryByRole('textbox')).toBeNull();
    });
});
