// @vitest-environment jsdom
import type { Component, ResponsiveCount } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { component, part } from '@/test/parts';
import FormRenderer from '@/components/form/form-renderer.svelte';
import { useFormStore } from '@/lib/use-form-store.svelte';

afterEach(cleanup);

const published = { op: 'isTrue', field: 'published' } as const;

const components = [
    { component: 'TextInput', name: 'title', label: 'Title', required: true, helperText: 'Shown in lists.' },
    { component: 'Toggle', name: 'published', label: 'Published', required: false },
    {
        component: 'DateTimePicker',
        name: 'published_at',
        label: 'Published at',
        required: false,
        visibleWhen: published,
        requiredWhen: published,
    },
] as Component[];

function renderForm(schema = components, columns?: ResponsiveCount) {
    const Form = component(() => {
        const store = useFormStore(() => ({ components: schema, operation: 'create' }));
        return () => part(FormRenderer, { store, resourceUrl: '/admin/posts', columns: columns! });
    });
    draw(() => part(Form));
}

describe('FormRenderer', () => {
    it("draws a field's label and helper text before its control's code has loaded, and leaves them in place", async () => {
        renderForm([
            { component: 'TagsInput', name: 'tags', label: 'Tags', required: false, helperText: 'At most five.' },
        ] as Component[]);
        const label = await screen.findByText('Tags');
        const helper = screen.getByText('At most five.');
        const control = await screen.findByLabelText('Tags');
        expect(screen.getByText('Tags')).toBe(label);
        expect(screen.getByText('At most five.')).toBe(helper);
        expect(control.getAttribute('aria-describedby')).toContain(helper.id);
    });

    it('draws toggle buttons with the form, whose rows would push the fields under them as their code came', () => {
        renderForm([
            {
                component: 'ToggleButtons',
                name: 'status',
                label: 'Status',
                required: false,
                options: [{ value: 'draft', label: 'Draft' }],
            },
        ] as Component[]);
        expect(screen.getByText('Draft')).toBeTruthy();
    });

    it("keeps the focus on the field it is told to focus through the page's initial navigate", async () => {
        const schema = [
            { component: 'TextInput', name: 'email', label: 'Email', required: false, autofocus: true },
            { component: 'TextInput', name: 'password', label: 'Password', required: false },
        ] as Component[];
        const Form = component(() => {
            const store = useFormStore(() => ({ components: schema, operation: 'create' }));
            return () => part(FormRenderer, { store, resourceUrl: '/admin/login', autofocus: 'password' });
        });
        draw(() => part(Form));
        expect(document.activeElement).toBe(screen.getByLabelText('Password'));
        await act(() => {
            document.dispatchEvent(
                new CustomEvent('inertia:navigate', { detail: { page: {}, type: 'initial', visitId: 'v' } }),
            );
        });
        expect(document.activeElement).toBe(screen.getByLabelText('Password'));
    });
});
