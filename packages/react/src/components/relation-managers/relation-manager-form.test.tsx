// @vitest-environment jsdom
import type { Component, Form, Resource, ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';
import { english } from '@/test/catalog';

afterEach(cleanup);

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/staff/1/edit',
        props: { panel: { locale: 'en', catalogUrl: english }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
});

const title = { component: 'TextInput', name: 'title', label: 'Title', required: true } as Component;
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

    it('asks before it closes on a changed form, unless the panel turns the question off', async () => {
        open();
        const cancel = () => fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Borrowing' } });
        cancel();
        const question = await screen.findByRole('alertdialog', { name: 'Discard your changes?' });
        fireEvent.click(within(question).getByRole('button', { name: 'Keep editing' }));
        await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
        expect(screen.getByLabelText('Title')).toHaveProperty('value', 'Borrowing');

        cancel();
        fireEvent.click(within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Discard' }));
        await waitFor(() => expect(screen.queryByLabelText('Title')).toBeNull());
        cleanup();

        const page = usePage();
        vi.mocked(usePage).mockReturnValue({
            ...page,
            props: { ...page.props, panel: { ...page.props.panel, withoutUnsavedChangesAlerts: true } },
        });
        open();
        fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Borrowing' } });
        cancel();
        await waitFor(() => expect(screen.queryByLabelText('Title')).toBeNull());
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it("opens on the content locale that the page's address names", async () => {
        vi.mocked(usePage).mockReturnValue({
            url: '/admin/staff/1?locale=vi',
            props: { panel: { locale: 'en', catalogUrl: english }, auth: { user: null } },
        } as unknown as ReturnType<typeof usePage>);
        const locales = {
            available: [
                { code: 'en', label: 'English' },
                { code: 'vi', label: 'Vietnamese' },
            ],
            active: 'en',
        };
        render(
            <RelationManagerForm
                resource={
                    { ...resource, form: { components: [{ ...title, translatable: true }], locales } } as Resource
                }
                managerUrl="/admin/staff/1/relations/posts"
                record={
                    { id: 7, title: { en: 'Ownership, explained', vi: 'Quyền sở hữu, giải thích' } } as ResourceRecord
                }
                only={['relationManagers.posts']}
                onClosed={() => {}}
            />,
        );
        expect(((await screen.findByLabelText(/Title/)) as HTMLInputElement).value).toBe('Quyền sở hữu, giải thích');
        expect((await screen.findByRole('button', { name: 'Vietnamese' })).getAttribute('aria-pressed')).toBe('true');
    });

    it('shows a locked record read-only, under the reason, with nothing to save', async () => {
        open({
            components: [
                { component: 'Callout', heading: 'The post is published.', status: 'warning' },
                { ...title, disabled: true },
            ] as Component[],
        } as Form);
        expect(screen.getByRole('note').textContent).toContain('The post is published.');
        const field = await screen.findByRole('textbox', { name: 'Title' });
        expect(field.getAttribute('aria-readonly')).toBe('true');
        const form = within(field.closest('form')!);
        expect(form.queryByRole('button', { name: 'Save changes' })).toBeNull();
        expect(form.getByRole('button', { name: 'Close' })).toBeDefined();
    });
});
