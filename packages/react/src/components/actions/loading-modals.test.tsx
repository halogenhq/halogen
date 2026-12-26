// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ActionModal } from '@/components/actions/action-modal';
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

const modal = { open: true, onOpenChange: () => {}, finalFocus: () => null, onClosed: () => {} };

async function show(action: Action) {
    render(
        <ActionModal
            action={action}
            name={action.name}
            url={`/admin/posts/12/actions/${action.name}`}
            resourceUrl="/admin/posts"
            slug="posts"
            options={{ key: '12', record: 'Hello' }}
            {...modal}
        />,
    );
    await act(() => vi.dynamicImportSettled());
}

describe('a modal that reads its record', () => {
    it("holds the line of a confirmation's description, and is described by its heading without one", async () => {
        await show(publish);
        const dialog = screen.getByRole('alertdialog', { name: 'Publish “Hello”' });
        expect(dialog.querySelector('[data-slot=skeleton]')).not.toBeNull();
        await act(async () => answer({}));
        await waitFor(() => expect(dialog.querySelector('[data-slot=skeleton]')).toBeNull());
        expect(dialog.getAttribute('aria-describedby')).toBe(within(dialog).getByRole('heading').id);
        expect(dialog.textContent).not.toContain('Are you sure');
    });
});
