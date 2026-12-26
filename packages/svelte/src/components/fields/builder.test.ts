// @vitest-environment jsdom
import type { Component, FormStore, OptionLabels, ResourceRecord } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { screen, waitFor, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';
import { opened } from '@/test/form';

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

const gap = { type: 'spacer', data: { height: 24 } };

describe('BuilderField', () => {
    it("heads a block with its type's icon when told", async () => {
        const blocks = [builder.blocks[0], { ...builder.blocks[1], icon: 'space' }];
        await renderForm({ id: 1, content: [gap] }, {}, { ...builder, blocks, blockIcons: true });
        const spacer = screen.getByRole('group', { name: 'Spacer 1' });
        expect(spacer.querySelector('svg')).not.toBeNull();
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
