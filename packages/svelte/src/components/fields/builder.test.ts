// @vitest-environment jsdom
import type { Component, FormStore, OptionLabels, ResourceRecord } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { screen, waitFor, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup, draw, showPage } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';
import { catalogOf } from '@/test/catalog';
import { opened } from '@/test/form';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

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

async function renderForm(
    record?: ResourceRecord,
    errors: Record<string, string> = {},
    field: object = builder,
    optionLabels: OptionLabels = {},
) {
    const store: { current?: FormStore } = {};
    const Form = component(() => {
        store.current = useFormStore(() => ({
            components: [field] as Component[],
            operation: record ? 'edit' : 'create',
            record,
            errors,
        }));
        return () => part(FormRenderer, { store: store.current!, resourceUrl: '/admin/pages', optionLabels });
    });
    draw(() => part(Form));
    await screen.findAllByRole('group', { name: 'Content' });
    return opened(store.current!);
}

const intro = { type: 'heading', data: { content: 'Intro', level: 'h2', anchor: 'intro' } };
const gap = { type: 'spacer', data: { height: 24 } };

describe('BuilderField', () => {
    it('adds a block of the type picked from its menu, with its fields defaults', async () => {
        const store = await renderForm();
        await fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Spacer' }));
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
        await fireEvent.input(text, 'How to');
        expect((store.current.values.content as unknown[])[1]).toEqual({
            type: 'heading',
            data: { content: 'How to', level: 'h3', anchor: '' },
        });
        expect(document.getElementById('content.0.data.anchor')?.closest('[hidden]')).toBeNull();
        expect(document.getElementById('content.1.data.anchor')?.closest('[hidden]')).not.toBeNull();
    });

    it('moves a block by the keys on its handle, and announces where it lands', async () => {
        const store = await renderForm({ content: [intro, gap] });
        expect(screen.queryByRole('button', { name: 'Move Spacer 2 up' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder Spacer 2' });
        await fireEvent.keyDown(handle, { key: ' ' });
        await fireEvent.keyDown(handle, { key: 'ArrowUp' });
        await fireEvent.keyDown(handle, { key: ' ' });
        expect(store.current.values.content).toEqual([gap, intro]);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped Spacer 2 at position 1 of 2'));
    });

    it('moves, clones and deletes blocks with its buttons, up to its max items', async () => {
        const store = await renderForm({ content: [intro, gap] }, {}, { ...builder, reorderableWithButtons: true });
        await fireEvent.click(screen.getByRole('button', { name: 'Move Spacer 2 up' }));
        expect(store.current.values.content).toEqual([gap, intro]);
        await fireEvent.click(screen.getByRole('button', { name: 'Duplicate Heading 2' }));
        expect(store.current.values.content).toEqual([gap, intro, intro]);
        expect(screen.queryByRole('button', { name: 'Add to Content' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Delete Spacer 1' }));
        expect(store.current.values.content).toEqual([intro, intro]);
    });

    it('adds a block between two, and deletes one once the user confirms', async () => {
        const store = await renderForm(
            { content: [intro, gap] },
            {},
            { ...builder, addBetween: true, requiresDeleteConfirmation: true },
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Insert after Heading 1' }));
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Spacer' }));
        expect(store.current.values.content).toEqual([intro, { type: 'spacer', data: { height: 16 } }, gap]);
        await fireEvent.click(screen.getByRole('button', { name: 'Delete Heading 1' }));
        const dialog = await screen.findByRole('alertdialog', { name: 'Delete Heading 1?' });
        await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete Heading 1' }));
        expect(store.current.values.content).toEqual([{ type: 'spacer', data: { height: 16 } }, gap]);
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

    it('offers the types of block by group with their icons, and no more of a type than it takes', async () => {
        const blocks = [
            { ...builder.blocks[0], icon: 'heading-1', group: 'Text' },
            { ...builder.blocks[1], icon: 'space', maxItems: 1 },
        ];
        await renderForm({ id: 1, content: [gap] }, {}, { ...builder, blocks });
        await fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        const heading = await screen.findByRole('menuitem', { name: 'Heading' });
        expect(heading.querySelector('svg')).not.toBeNull();
        expect(screen.getByText('Text')).toBeDefined();
        // The list holds its one spacer already.
        expect(screen.getByRole('menuitem', { name: 'Spacer' }).hasAttribute('data-disabled')).toBe(true);
        expect(screen.queryByRole('button', { name: /Clone Spacer/ })).toBeNull();
    });

    it('filters the types of block as the user types into a searchable picker', async () => {
        const store = await renderForm(undefined, {}, { ...builder, searchable: true });
        await fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        const search = await screen.findByRole('combobox', { name: 'Search the blocks' });
        await fireEvent.input(search, 'spa');
        expect(screen.queryByRole('option', { name: 'Heading' })).toBeNull();
        await fireEvent.click(screen.getByRole('option', { name: 'Spacer' }));
        expect(store.current.values.content).toEqual([{ type: 'spacer', data: { height: 16 } }]);
    });

    // T35.9: the picker's search announces what it leaves in the panel's language, not UI SDK's English.
    it("says how many types of block the picker's search leaves in the panel's language", async () => {
        showPage('/admin', {
            panel: {
                locale: 'vi',
                catalogUrl: catalogOf({
                    'controls.results.one': ':count kết quả',
                    'controls.results.other': ':count kết quả',
                    'forms.fields.builder.empty': 'Không có kết quả',
                }),
                formattingLocale: 'vi',
            },
            auth: { user: null },
        });
        await renderForm(undefined, {}, { ...builder, searchable: true });
        await fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        const search = await screen.findByRole('combobox', { name: 'Search the blocks' });
        const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');
        await fireEvent.input(search, 'spa');
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        await fireEvent.input(search, 'zz');
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });

    it("heads a block with its type's icon when told", async () => {
        const blocks = [builder.blocks[0], { ...builder.blocks[1], icon: 'space' }];
        await renderForm({ id: 1, content: [gap] }, {}, { ...builder, blocks, blockIcons: true });
        const spacer = screen.getByRole('group', { name: 'Spacer 1' });
        expect(spacer.querySelector('svg')).not.toBeNull();
    });

    it("shows a block's values until the user edits it, and a new block's form at once", async () => {
        await renderForm({ id: 1, content: [gap] }, {}, { ...builder, blockPreviews: true });
        const spacer = screen.getByRole('group', { name: 'Spacer 1' });
        expect(within(spacer).queryByRole('spinbutton', { name: 'Height' })).toBeNull();
        expect(await within(spacer).findByText('24')).toBeDefined();
        await fireEvent.click(within(spacer).getByRole('button', { name: 'Edit Spacer 1' }));
        expect(await within(spacer).findByRole('spinbutton', { name: 'Height' })).toBeDefined();
        await fireEvent.click(screen.getByRole('button', { name: 'Add to Content' }));
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Heading' }));
        expect(await screen.findByRole('textbox', { name: 'Text' })).toBeDefined();
    });

    it("searches a block's related records at the block's path, and shows the record each block chose", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([{ value: '9', label: 'Async in practice' }]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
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
        await renderForm(
            {
                id: 1,
                content: [
                    { type: 'story', data: { post_id: 9 } },
                    { type: 'story', data: { post_id: 7 } },
                ],
            },
            {},
            { ...builder, blocks: [story] },
            { 'content.story.post_id': chosen },
        );
        const first = screen.getByRole('group', { name: 'Story 1' });
        const post = (await within(first).findByRole('combobox', { name: 'Post' })) as HTMLInputElement;
        expect(post.value).toBe('Async in practice');
        const second = screen.getByRole('group', { name: 'Story 2' });
        expect((within(second).getByRole('combobox', { name: 'Post' }) as HTMLInputElement).value).toBe(
            'Lifetimes, explained',
        );
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: '/admin/pages/fields/content.story.post_id/options' }),
            ),
        );
    });

    it("shows the record that each block's polymorphic relation chose of its type, and searches its type's", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const feature = {
            name: 'feature',
            label: 'Feature',
            columns: {},
            children: [
                {
                    component: 'FusedGroup',
                    label: 'Lead',
                    columns: { default: 1, md: 2, '2xl': 3 },
                    children: [
                        {
                            component: 'Select',
                            name: 'lead_type',
                            label: 'Lead type',
                            required: false,
                            nullable: true,
                            options: [
                                { value: 'post', label: 'Post' },
                                { value: 'meetup', label: 'Meetup' },
                            ],
                        },
                        {
                            component: 'Select',
                            name: 'lead_id',
                            label: 'Lead',
                            required: false,
                            nullable: true,
                            searchable: true,
                            searchResults: true,
                            optionsFrom: 'lead_type',
                            columnSpan: { default: 2 },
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
        await renderForm(
            {
                id: 1,
                content: [
                    { type: 'feature', data: { lead_type: 'post', lead_id: 3 } },
                    { type: 'feature', data: { lead_type: 'meetup', lead_id: 3 } },
                ],
            },
            {},
            { ...builder, blocks: [feature] },
            { 'content.feature.lead_id': leads },
        );
        const lead = (block: string) =>
            within(screen.getByRole('group', { name: block })).getByRole('combobox', {
                name: 'Lead',
            }) as HTMLInputElement;
        expect(lead('Feature 1').value).toBe('Rust 2027');
        expect(lead('Feature 2').value).toBe('Rust Hanoi #12');
        await fireEvent.click(lead('Feature 2'));
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({
                    url: '/admin/pages/fields/content.feature.lead_id/options',
                    params: expect.objectContaining({ parent: 'meetup' }),
                }),
            ),
        );
    });
});
