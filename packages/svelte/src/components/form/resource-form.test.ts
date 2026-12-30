// @vitest-environment jsdom
import type { Component as Schema, Resource } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Component } from 'svelte';
import { part } from '@/test/parts';
import { ResourceForm } from '@/components/form/resource-form';

const renders = vi.hoisted(() => ({ form: 0 }));

vi.mock('@/components/form/form-renderer.svelte', async (original) => {
    const { default: Actual } = await original<{ default: Component<any> }>();
    const { counted } = await import('@/test/commits');
    return { default: counted(Actual, () => String(renders.form++)) };
});

afterEach(cleanup);

const text = (name: string, label: string) => ({ component: 'TextInput', name, label, required: true });

const issues = {
    slug: 'issues',
    modelLabel: 'issue',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { columns: {}, components: [text('title', 'Title')] },
    table: {},
} as unknown as Resource;

describe('ResourceForm', () => {
    it.each([
        ["one card in the card's footer", [text('title', 'Title')], true],
        [
            'several cards under them',
            [text('title', 'Title'), { component: 'Section', heading: 'Cover', children: [text('line', 'Line')] }],
            false,
        ],
    ])('keeps the buttons at the end of %s, once the resource takes them off the window', (_, components, inCard) => {
        const resource = { ...issues, form: { columns: {}, components: components as Schema[] } };
        draw(() => part(ResourceForm, { resource }));
        const button = screen.getByRole('button', { name: 'Create' });
        expect(!!button.closest('[data-slot="card-footer"]')).toBe(inCard);
        expect(button.closest('[data-sticky-action-bar]')).toBeNull();
    });

    it('draws its form again for no letter, the one that leaves it unsaved among them', async () => {
        renders.form = 0;
        draw(() => part(ResourceForm, { resource: issues, record: { id: 1, title: 'Spring' } }));
        const title = screen.getByRole('textbox', { name: 'Title' });
        expect(renders.form).toBe(1);
        for (const value of ['Spring i', 'Spring is', 'Spring iss']) await fireEvent.input(title, value);
        expect(renders.form).toBe(1);
        expect((title as HTMLInputElement).value).toBe('Spring iss');
    });
});
