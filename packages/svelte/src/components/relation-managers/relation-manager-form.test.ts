// @vitest-environment jsdom
import type { Component, Form, Resource, ResourceRecord } from '@halogenhq/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RelationManagerForm from '@/components/relation-managers/relation-manager-form/form-modal.svelte';
import { english } from '@/test/catalog';

afterEach(cleanup);

beforeEach(() => {
    showPage('/admin/staff/1/edit', { panel: { locale: 'en', catalogUrl: english }, auth: { user: null } });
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
            panel: { locale: 'en', catalogUrl: english, withoutUnsavedChangesAlerts: true },
            auth: { user: null },
        });
        await open();
        await fireEvent.input(screen.getByLabelText('Title'), { target: { value: 'Borrowing' } });
        await cancel();
        await waitFor(() => expect(screen.queryByLabelText('Title')).toBeNull());
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it("opens on the content locale that the page's address names", async () => {
        showPage('/admin/staff/1?locale=vi', { panel: { locale: 'en', catalogUrl: english }, auth: { user: null } });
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
        const field = await screen.findByRole('textbox', { name: 'Title' });
        expect(field.getAttribute('aria-readonly')).toBe('true');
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
});
