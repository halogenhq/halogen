// @vitest-environment jsdom
import type { Action, Component } from '@halogenhq/core';
import { http } from '@inertiajs/svelte';
import { screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionModal } from '@/components/actions/action-modal';
import ViewModal from '@/components/actions/view-modal.svelte';

const text = (name: string, label: string) =>
    ({ component: 'TextInput', name, label, required: false }) as unknown as Component;
const schedule = {
    name: 'schedule',
    label: 'Schedule',
    requiresConfirmation: false,
    recordModal: true,
    schema: [text('title', 'Title'), text('note', 'Note')],
} as unknown as Action;
const publish = { name: 'publish', label: 'Publish', requiresConfirmation: true, recordModal: true } as Action;

let answer: (data: object) => void;

beforeEach(() => {
    const request = () =>
        new Promise((resolve) => {
            answer = (data) => resolve({ status: 200, data: JSON.stringify(data), headers: {} });
        });
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const modal = { open: true, finalFocus: () => null, onClosed: () => {} };

async function show(action: Action) {
    await render(() =>
        part(ActionModal, {
            action,
            name: action.name,
            url: `/admin/posts/12/actions/${action.name}`,
            resourceUrl: '/admin/posts',
            slug: 'posts',
            options: { key: '12', record: 'Hello' },
            ...modal,
        }),
    );
    await vi.dynamicImportSettled();
    await tick();
}

describe('a modal that reads its record', () => {
    it("shows the form's labels and its buttons at once, then its first empty field takes the focus", async () => {
        await show(schedule);
        const dialog = screen.getByRole('dialog', { name: 'Schedule “Hello”' });
        expect(within(dialog).getByText('Title')).toBeTruthy();
        expect(within(dialog).queryByRole('textbox')).toBeNull();
        expect(within(dialog).getByText('Loading Schedule “Hello”…')).toBeTruthy();
        expect(within(dialog).getByRole<HTMLButtonElement>('button', { name: 'Schedule' }).disabled).toBe(true);
        expect(within(dialog).getByRole<HTMLButtonElement>('button', { name: 'Cancel' }).disabled).toBe(false);
        await waitFor(() => expect(document.activeElement).toBe(within(dialog).getByRole('heading')));

        await answer({ fill: { title: 'Rust night', note: null } });
        await tick();
        await waitFor(() => expect(document.activeElement).toBe(within(dialog).getByRole('textbox', { name: 'Note' })));
        expect(within(dialog).getByRole<HTMLInputElement>('textbox', { name: 'Title' }).value).toBe('Rust night');
        expect(within(dialog).getByRole<HTMLButtonElement>('button', { name: 'Schedule' }).disabled).toBe(false);
    });

    it("holds the line of a confirmation's description, and is described by its heading without one", async () => {
        await show(publish);
        const dialog = screen.getByRole('alertdialog', { name: 'Publish “Hello”' });
        expect(dialog.querySelector('[data-slot=skeleton]')).not.toBeNull();
        await answer({});
        await tick();
        await waitFor(() => expect(dialog.querySelector('[data-slot=skeleton]')).toBeNull());
        expect(dialog.getAttribute('aria-describedby')).toBe(within(dialog).getByRole('heading').id);
        expect(textOf(dialog)).not.toContain('Are you sure');
    });

    it("is described by the record's own words once they arrive", async () => {
        await show(publish);
        const dialog = screen.getByRole('alertdialog');
        await answer({ description: 'Readers get an email.' });
        await tick();
        const description = await within(dialog).findByText('Readers get an email.');
        await waitFor(() => expect(dialog.getAttribute('aria-describedby')).toBe(description.id));
    });

    it('names the record that it views while the record loads', async () => {
        await render(() =>
            part(ViewModal, { resourceUrl: '/admin/posts', recordKey: '12', record: 'Hello', ...modal }),
        );
        await vi.dynamicImportSettled();
        await tick();
        const dialog = screen.getByRole('dialog', { name: 'View Hello' });
        expect(dialog.querySelector('[data-slot=skeleton]')).not.toBeNull();
    });
});
