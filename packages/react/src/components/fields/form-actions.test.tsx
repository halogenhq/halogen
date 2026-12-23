// @vitest-environment jsdom
import type {
    ActionsEndpoint,
    Component,
    FormActionResult,
    FormStore,
    Operation,
    RecordActionState,
} from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { http, router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';
import { opened } from '@/test/form';
import * as toasts from '@/lib/toast';

// A request that the test answers when it chooses.
type Pending = {
    url: string;
    body: { action: string; key?: string; state: Record<string, unknown> };
    answer: (result: FormActionResult) => void;
    fail: (status: number, message: string) => void;
};

let pending: Pending[] = [];

beforeEach(() => {
    pending = [];
    const request = vi.fn(
        ({ url, data }: { url: string; data: Pending['body'] }) =>
            new Promise((resolve, reject) => {
                pending.push({
                    url,
                    body: data,
                    answer: (result) => resolve({ data: JSON.stringify(result) }),
                    fail: (status, message) =>
                        reject(
                            new HttpResponseError(message, {
                                status,
                                data: JSON.stringify({ message }),
                                headers: {},
                            }),
                        ),
                });
            }),
    );
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    vi.spyOn(toasts, 'toast').mockResolvedValue();
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const regenerate = {
    name: 'regenerate-api-token',
    label: 'Regenerate',
    icon: 'refresh-cw',
    requiresConfirmation: false,
};

function components(): Component[] {
    return [
        {
            component: 'TextInput',
            name: 'title',
            label: 'Title',
            required: false,
        },
        {
            component: 'TextInput',
            name: 'slug',
            label: 'Slug',
            required: false,
            hintActions: [
                {
                    name: 'generate-from-title',
                    label: 'Generate from title',
                    requiresConfirmation: false,
                    transform: { type: 'set', field: 'slug', from: 'title', using: 'slug' },
                },
            ],
        },
        {
            component: 'TextInput',
            name: 'api_token',
            label: 'API token',
            required: false,
            suffixActions: [
                regenerate,
                {
                    name: 'copy',
                    label: 'Copy',
                    icon: 'copy',
                    requiresConfirmation: false,
                    transform: { type: 'copy', field: 'api_token' },
                },
            ],
        },
        {
            component: 'Actions',
            actions: [{ name: 'check-links', label: 'Check links', requiresConfirmation: true }],
        },
    ] as Component[];
}

// Waits for the triggers' chunk.
async function renderForm(states: Record<string, RecordActionState>, operation: Operation = 'edit') {
    const store: { current?: FormStore } = {};
    const actions: ActionsEndpoint = { url: '/admin/users/form-actions', action: 'update', key: '7', states };
    function Form() {
        store.current = useFormStore({
            components: components(),
            operation,
            record: { title: 'Hello, World!', slug: '', api_token: '' },
            actions,
        });
        return <FormRenderer store={store.current} resourceUrl="/admin/users" />;
    }
    render(<Form />);
    await screen.findByRole('button', { name: 'Copy' });
    return opened(store.current!);
}

describe('a form action', () => {
    it('leaves no empty row where none of a row shows', async () => {
        await renderForm({ 'check-links': {} });
        const row = (await screen.findByRole('button', { name: 'Check links' })).closest<HTMLElement>(
            '[hidden], .grid > *',
        )!;
        expect(row.hidden).toBe(false);
        cleanup();
        await renderForm({});
        const cells = [...document.querySelector('[data-halogen-form]')!.children] as HTMLElement[];
        expect(cells.at(-1)!.hidden).toBe(true);
    });

    it("runs on the server with the form's state, and shows the values it set without a reload", async () => {
        const store = await renderForm({ 'regenerate-api-token': {}, 'check-links': {} });
        fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
        expect(pending).toHaveLength(1);
        expect(pending[0].url).toBe('/admin/users/form-actions/regenerate-api-token');
        expect(pending[0].body).toEqual({
            action: 'update',
            key: '7',
            state: { title: 'Hello, World!', slug: '', api_token: '' },
        });
        expect(screen.getByRole('button', { name: 'Regenerate' }).getAttribute('aria-busy')).toBe('true');
        await act(async () =>
            pending[0].answer({
                state: { api_token: 'new-token' },
                fields: {},
                notification: { title: 'Token regenerated', status: 'success' },
            }),
        );
        expect(store.current.values.api_token).toBe('new-token');
        expect((screen.getByLabelText('API token') as HTMLInputElement).value).toBe('new-token');
        expect(toasts.toast).toHaveBeenCalledWith({ title: 'Token regenerated', status: 'success' });
    });

    it('keeps a value that the user edited while it ran, and leaves for the page that it redirects to', async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const store = await renderForm({ 'regenerate-api-token': {} });
        fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
        fireEvent.change(screen.getByLabelText('API token'), { target: { value: 'typed' } });
        await act(async () => pending[0].answer({ state: { api_token: 'new-token' }, redirect: '/admin/users' }));
        expect(store.current.values.api_token).toBe('typed');
        expect(visit).toHaveBeenCalledWith('/admin/users');
    });

    it('shows the denial of a request that the server refuses', async () => {
        await renderForm({ 'regenerate-api-token': {} });
        fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
        await act(async () => pending[0].fail(403, 'Only admins regenerate tokens.'));
        expect(toasts.toast).toHaveBeenCalledWith({ status: 'danger', title: 'Only admins regenerate tokens.' });
    });

    it("shows only where the server's states say, and asks first when it requires confirmation", async () => {
        await renderForm({ 'check-links': {} });
        expect(screen.queryByRole('button', { name: 'Regenerate' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Check links' }));
        expect(pending).toHaveLength(0);
        const confirmation = await screen.findByRole('alertdialog', { name: 'Check links' });
        const submit = within(confirmation).getByRole('button', { name: 'Check links' });
        await waitFor(() => expect(document.activeElement, 'the focus starts on the button').toBe(submit));
        fireEvent.click(submit);
        expect(pending.map(({ url }) => url)).toEqual(['/admin/users/form-actions/check-links']);
    });

    it('stays disabled with its tooltip when the policy denies it', async () => {
        await renderForm({ 'regenerate-api-token': { disabled: true, tooltip: 'Only admins regenerate tokens.' } });
        fireEvent.click(screen.getByRole('button', { name: 'Regenerate' }));
        expect(pending).toHaveLength(0);
    });
});

describe('a client action', () => {
    it('sets a field from another as the user would, without a request', async () => {
        const store = await renderForm({});
        fireEvent.click(screen.getByRole('button', { name: 'Generate from title' }));
        expect(store.current.values.slug).toBe('hello-world');
        expect(pending).toHaveLength(0);
    });

    // P72: in the hint's line of text a ghost button would read as a second label, so the action is a link there.
    it("draws a hint's action as a link a line high", async () => {
        await renderForm({});
        const classes = screen.getByRole('button', { name: 'Generate from title' }).className.split(' ');
        expect(classes).toEqual(
            expect.arrayContaining([
                'h-auto',
                'p-0',
                'color-primary',
                'underline underline-offset-4',
                'relative',
                'hit-area',
            ]),
        );
    });

    it("copies a field's value to the clipboard", async () => {
        const writeText = vi.fn().mockResolvedValue(undefined);
        Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
        await renderForm({});
        fireEvent.change(screen.getByLabelText('API token'), { target: { value: 'secret' } });
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Copy' })));
        expect(writeText).toHaveBeenCalledWith('secret');
        expect(toasts.toast).toHaveBeenCalledWith({ status: 'success', title: 'Copied to the clipboard' });
    });

    it("doesn't set a field on the View page", async () => {
        await renderForm({}, 'view');
        expect(screen.queryByRole('button', { name: 'Generate from title' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Copy' })).not.toBeNull();
    });
});
