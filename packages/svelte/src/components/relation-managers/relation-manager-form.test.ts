// @vitest-environment jsdom
import type { Component, Form, Resource, ResourceRecord } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { http, router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RelationManagerForm from '@/components/relation-managers/relation-manager-form/form-modal.svelte';
import { english } from '@/test/catalog';

afterEach(cleanup);

beforeEach(() => {
    showPage('/admin/staff/1/edit', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english },
        auth: { user: null },
    });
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

async function open(lockedForm?: Form) {
    await render(() =>
        part(RelationManagerForm, {
            resource,
            managerUrl: '/admin/staff/1/relations/posts',
            record,
            only: ['relationManagers.posts'],
            lockedForm,
            onClosed: () => {},
        }),
    );
}

describe('RelationManagerForm', () => {
    it('edits the record with the manager form', async () => {
        await open();
        expect(screen.getByLabelText('Title')).toHaveProperty('disabled', false);
        expect(screen.getByRole('button', { name: 'Save changes' })).toBeDefined();
    });

    it('asks before it closes on a changed form, unless the panel turns the question off', async () => {
        await open();
        const cancel = async () => fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        await fireEvent.input(screen.getByLabelText('Title'), { target: { value: 'Borrowing' } });
        await cancel();
        const question = await screen.findByRole('alertdialog', { name: 'Discard your changes?' });
        await fireEvent.click(within(question).getByRole('button', { name: 'Keep editing' }));
        await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
        expect(screen.getByLabelText('Title')).toHaveProperty('value', 'Borrowing');

        await cancel();
        await fireEvent.click(
            within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Discard changes' }),
        );
        await waitFor(() => expect(screen.queryByLabelText('Title')).toBeNull());
        cleanup();

        showPage('/admin/staff/1/edit', {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, withoutUnsavedChangesAlerts: true },
            auth: { user: null },
        });
        await open();
        await fireEvent.input(screen.getByLabelText('Title'), { target: { value: 'Borrowing' } });
        await cancel();
        await waitFor(() => expect(screen.queryByLabelText('Title')).toBeNull());
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it("opens on the content locale that the page's address names", async () => {
        showPage('/admin/staff/1?locale=vi', {
            panel: { path: '/admin', locale: 'en', catalogUrl: english },
            auth: { user: null },
        });
        const locales = {
            available: [
                { code: 'en', label: 'English' },
                { code: 'vi', label: 'Vietnamese' },
            ],
            active: 'en',
        };
        await render(() =>
            part(RelationManagerForm, {
                resource: {
                    ...resource,
                    form: { components: [{ ...title, translatable: true }], locales },
                } as Resource,
                managerUrl: '/admin/staff/1/relations/posts',
                record: {
                    id: 7,
                    title: { en: 'Ownership, explained', vi: 'Quyền sở hữu, giải thích' },
                } as ResourceRecord,
                only: ['relationManagers.posts'],
                onClosed: () => {},
            }),
        );
        expect(((await screen.findByLabelText(/Title/)) as HTMLInputElement).value).toBe('Quyền sở hữu, giải thích');
        expect((await screen.findByRole('button', { name: 'Vietnamese' })).getAttribute('aria-pressed')).toBe('true');
    });

    it('shows a locked record read-only, under the reason, with nothing to save', async () => {
        await open({
            components: [
                { component: 'Callout', heading: 'The post is published.', status: 'warning' },
                { ...title, disabled: true },
            ] as Component[],
        } as Form);
        expect(textOf(screen.getByRole('note'))).toContain('The post is published.');
        const field = await screen.findByRole('group', { name: 'Title' });
        expect(screen.queryByRole('textbox')).toBeNull();
        const form = within(field.closest('form')!);
        expect(form.queryByRole('button', { name: 'Save changes' })).toBeNull();
        expect(form.getByRole('button', { name: 'Close' })).toBeDefined();
    });

    it("shows the row's title and the form's place while its record loads, then its first empty field", async () => {
        const note = { component: 'TextInput', name: 'note', label: 'Note', required: false } as Component;
        const props = {
            resource: { ...resource, form: { components: [title, note] } } as Resource,
            managerUrl: '/admin/staff/1/relations/posts',
            only: ['relationManagers.posts'],
            onClosed: vi.fn(),
        };
        const { rerender } = await render(() => part(RelationManagerForm, { ...props, record, status: 'loading' }));
        const dialog = screen.getByRole('dialog', { name: 'Edit Ownership, explained' });
        const heading = within(dialog).getByRole('heading');
        await waitFor(() => expect(document.activeElement).toBe(heading));
        expect(within(dialog).getByText('Title')).toBeDefined();
        expect(within(dialog).queryByRole('textbox')).toBeNull();
        expect(screen.getByRole('button', { name: 'Save changes' })).toHaveProperty('disabled', true);

        await rerender(() => part(RelationManagerForm, { ...props, record: { ...record, note: null } }));
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Note' })));
        expect(screen.getByRole('button', { name: 'Save changes' })).toHaveProperty('disabled', false);
    });

    it("uploads a file for the manager's form, by its path under the panel", async () => {
        const request = vi.fn<(config: { url: string }) => Promise<unknown>>(async () => ({
            status: 200,
            data: '{"token":"t-1"}',
            headers: {},
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const cover = { component: 'FileUpload', name: 'cover', label: 'Cover', required: false } as Component;
        await render(() =>
            part(RelationManagerForm, {
                resource: { ...resource, form: { components: [cover] } } as Resource,
                managerUrl: '/admin/staff/1/relations/posts',
                record: { ...record, cover: null },
                only: ['relationManagers.posts'],
                onClosed: () => {},
            }),
        );
        await waitFor(() => expect(document.querySelector('input[type=file]')).not.toBeNull());
        const files = [new File(['pdf'], 'talk.pdf', { type: 'application/pdf' })];
        await fireEvent.change(document.querySelector('input[type=file]')!, { target: { files } });
        await waitFor(() => expect(request).toHaveBeenCalledOnce());
        const sent = new URL(request.mock.calls[0][0].url, 'https://forge.test');
        expect(sent.pathname).toBe('/admin/uploads');
        expect(Object.fromEntries(sent.searchParams)).toEqual({
            resource: 'staff/1/relations/posts',
            record: '7',
            field: 'cover',
        });
    });

    it('closes once its record failed to load', async () => {
        const onClosed = vi.fn();
        const props = { resource, managerUrl: '/x', record, only: ['posts'], onClosed };
        const { rerender } = await render(() => part(RelationManagerForm, { ...props, status: 'loading' }));
        await rerender(() => part(RelationManagerForm, { ...props, status: 'failed' }));
        await waitFor(() => expect(onClosed).toHaveBeenCalled());
    });

    it("draws a wizard's buttons in the modal's footer, inside its form", async () => {
        const step = (label: string, field: object) => ({
            component: 'Step',
            key: label.toLowerCase(),
            label,
            children: [field],
        });
        const body = { component: 'TextInput', name: 'body', label: 'Body', required: false };
        const children = [step('Post', title), step('Text', body)];
        const steps = [{ component: 'Wizard', children }] as unknown as Component[];
        await render(() =>
            part(RelationManagerForm, {
                resource: { ...resource, form: { components: steps }, table: {} } as unknown as Resource,
                managerUrl: '/x',
                only: ['posts'],
                onClosed: () => {},
            }),
        );
        const next = await screen.findByRole('button', { name: 'Next' });
        const footer = next.closest<HTMLElement>('[data-slot=dialog-footer]')!;
        const names = () =>
            within(footer)
                .getAllByRole('button')
                .map((button) => textOf(button));
        expect(names()).toEqual(['Cancel', 'Next']);
        expect(next.closest('form')).toBe((await screen.findByLabelText(/Title/)).closest('form'));
        expect(next).toHaveProperty('type', 'submit');
    });

    it('closes once a save button saved the record with its values', async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation((_, __, options) => {
            void options?.onSuccess?.({ flash: {} } as Page);
        });
        const onClosed = vi.fn();
        const field = { component: 'Toggle', name: 'published', label: 'Published', required: false } as Component;
        const saveButtons = [{ name: 'publish', label: 'Publish', values: { published: true } }];
        const props = {
            resource: { ...resource, form: { components: [title, field], saveButtons } } as Resource,
            managerUrl: '/admin/staff/1/relations/posts',
            record: { ...record, published: false },
            only: ['relationManagers.posts'],
            onClosed,
        };
        await render(() => part(RelationManagerForm, props));
        await fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        await waitFor(() => expect(onClosed).toHaveBeenCalled());
        expect(patch.mock.calls[0][0]).toBe('/admin/staff/1/relations/posts/7?_button=publish');
        patch.mockRestore();
    });

    it('creates the record at the Enter key, and starts over for the next at the button alone', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation((_, __, options) => {
            void options?.onSuccess?.({ flash: {} } as Page);
        });
        const onClosed = vi.fn();
        const props = {
            resource,
            managerUrl: '/admin/staff/1/relations/posts',
            only: ['relationManagers.posts'],
            onClosed,
        };
        const user = userEvent.setup();
        await render(() => part(RelationManagerForm, props));
        await user.type(screen.getByLabelText('Title'), 'Borrowing');
        await user.click(screen.getByRole('button', { name: 'Create and add another' }));
        await waitFor(() => expect(screen.getByLabelText('Title')).toHaveProperty('value', ''));
        expect(onClosed).not.toHaveBeenCalled();

        await user.type(screen.getByLabelText('Title'), 'Lifetimes{Enter}');
        await waitFor(() => expect(onClosed).toHaveBeenCalled());
        expect(post).toHaveBeenCalledTimes(2);
        post.mockRestore();
    });
});
