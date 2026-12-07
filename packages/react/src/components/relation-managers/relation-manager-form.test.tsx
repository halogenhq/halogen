// @vitest-environment jsdom
import type { AnyComponent, Form, Resource, ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../../crates/halogen/resources/lang/en.json';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';

afterEach(cleanup);

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/staff/1/edit',
        props: { panel: { locale: 'en' }, auth: { user: null }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

const title = { component: 'TextInput', name: 'title', label: 'Title', required: true } as AnyComponent;
const resource = {
    slug: 'posts',
    modelLabel: 'post',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { components: [title] },
    table: { createAnother: true },
} as unknown as Resource;
const record = { id: 7, title: 'Ownership, explained' } as ResourceRecord;

function open(lockedForm?: Form) {
    render(
        <RelationManagerForm
            resource={resource}
            managerUrl="/admin/staff/1/relations/posts"
            record={record}
            only={['relationManagers.posts']}
            lockedForm={lockedForm}
            onClosed={() => {}}
        />,
    );
}

describe('RelationManagerForm', () => {
    it('edits the record with the manager form', () => {
        open();
        expect(screen.getByLabelText('Title')).toHaveProperty('disabled', false);
        expect(screen.getByRole('button', { name: 'Save changes' })).toBeDefined();
    });

    it('shows a locked record read-only, under the reason, with nothing to save', async () => {
        open({
            components: [
                { component: 'Callout', heading: 'The post is published.', status: 'warning' },
                { ...title, disabled: true },
            ] as AnyComponent[],
        } as Form);
        expect(screen.getByRole('note').textContent).toContain('The post is published.');
        const field = await screen.findByRole('textbox', { name: 'Title' });
        expect(field.getAttribute('aria-readonly')).toBe('true');
        const form = within(field.closest('form')!);
        expect(form.queryByRole('button', { name: 'Save changes' })).toBeNull();
        expect(form.getByRole('button', { name: 'Close' })).toBeDefined();
    });
});
