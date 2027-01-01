// @vitest-environment jsdom
import type { Resource } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { ResourceForm } from '@/components/form/resource-form';

const renders = vi.hoisted(() => ({ form: 0 }));

vi.mock('@/components/form/form-renderer.vue', async (original) => {
    const { default: Actual } = await original<{ default: object }>();
    const count = () => void renders.form++;
    return { default: { ...Actual, beforeMount: count, beforeUpdate: count } };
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
    it('draws its form again for no letter, the one that leaves it unsaved among them', async () => {
        renders.form = 0;
        draw(() => h(ResourceForm, { resource: issues, record: { id: 1, title: 'Spring' } }));
        const title = screen.getByRole('textbox', { name: 'Title' });
        expect(renders.form).toBe(1);
        for (const value of ['Spring i', 'Spring is', 'Spring iss']) await fireEvent.update(title, value);
        expect(renders.form).toBe(1);
        expect((title as HTMLInputElement).value).toBe('Spring iss');
    });
});
