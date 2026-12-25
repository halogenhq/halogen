// @vitest-environment jsdom
import { userStorageKey, type Conversation } from '@halogenhq/core';
import { http, HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Assistant } from '@/components/assistant/assistant';
import { english } from '@/test/catalog';

const announce = vi.hoisted(() => vi.fn());
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));
vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce,
}));

const url = '/admin/assistant/conversations';
const kept = userStorageKey('assistant', { auth: { user: { id: 1 } } } as never, '/admin');
const at = '2026-12-17T08:00:00Z';
const LONG = 'Which posts by the guest writers of the spring issue still wait for a second read by an editor';
let conversations: Conversation[];
let failing: boolean;
const request = vi.fn(async ({ method, url: path, data, params }: HttpRequestConfig) => {
    if (failing) throw new HttpResponseError('Failed', { status: 500, headers: {}, data: '{}' });
    const id = path.slice(url.length + 1);
    const found = conversations.find((each) => each.id === id);
    const answer = (body: unknown) => ({ status: 200, headers: {}, data: JSON.stringify(body) });
    if (!id) {
        const from = params?.cursor ? conversations.findIndex((each) => each.id === params.cursor) + 1 : 0;
        const page = conversations.slice(from, from + 2);
        const more = conversations.length > from + 2;
        return answer({ data: page, ...(more && { nextCursor: page[1].id }) });
    }
    if (!found) throw new HttpResponseError('Not found', { status: 404, headers: {}, data: '{}' });
    if (method === 'patch') return answer(Object.assign(found, data));
    if (method === 'delete') return answer((conversations = conversations.filter((each) => each !== found)));
    const message = {
        id: 'm1',
        role: 'user',
        metadata: { conversationId: id, createdAt: at },
        parts: [{ type: 'text', text: `Asked in ${id}` }],
    };
    return answer({ conversation: found, messages: [message] });
});

beforeEach(() => {
    failing = false;
    conversations = [
        { id: 'c1', title: LONG, lastMessageAt: at },
        { id: 'c2', title: 'Slow pages', lastMessageAt: at, status: 'running' },
        { id: 'c3', title: 'New writers', lastMessageAt: at, status: 'awaitingApproval' },
    ];
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as never);
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        component: 'Halogen/Resources/Index',
        props: {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, assistant: { conversationsUrl: url } },
            auth: { user: { id: 1 } },
        },
    } as unknown as ReturnType<typeof usePage>);
});
afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    request.mockClear();
    announce.mockClear();
    localStorage.clear();
});

async function history() {
    render(<Assistant tools={(content) => content} />);
    fireEvent.click(screen.getByRole('button', { name: 'Conversations' }));
    const popup = await screen.findByRole('dialog', { name: 'Conversations' });
    const row = (name: RegExp) => within(popup).getByRole('button', { name });
    const act = async (title: string, name: 'Rename' | 'Delete') => {
        fireEvent.click(within(popup).getByRole('button', { name: `Open actions for ${title}` }));
        fireEvent.click(await screen.findByRole('menuitem', { name }));
    };
    return { popup, row, act };
}

describe("the user's conversations", () => {
    it('list with their state, open one in place of the thread, and mark it', async () => {
        const { popup, row } = await history();
        await waitFor(() => expect(row(/^Slow pages/).textContent).toContain('Working…'));
        expect(
            row(/^Which posts by/)
                .querySelector('time')!
                .getAttribute('datetime'),
        ).toBe('2026-12-17T08:00:00.000Z');
        expect((await axe.run(popup, { rules: { 'color-contrast': { enabled: false } } })).violations).toEqual([]);
        fireEvent.click(row(/^Which posts by/));
        expect(await screen.findByText('Asked in c1')).toBeTruthy();
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
        expect(localStorage.getItem(kept)).toBe('c1');

        fireEvent.click(screen.getByRole('button', { name: 'Conversations' }));
        const current = await screen.findByRole('button', { name: /^Which posts by/ });
        expect(current.getAttribute('aria-current')).toBe('true');
    });

    it('show more from the page after, with the focus on the first that comes', async () => {
        const { popup, row } = await history();
        fireEvent.click(await within(popup).findByRole('button', { name: 'Show more' }));
        await waitFor(() => expect(document.activeElement).toBe(row(/^New writers/)));
        expect(row(/^New writers/).textContent).toContain('Waiting for your answer');
        expect(within(popup).queryByRole('button', { name: 'Show more' })).toBeNull();
    });

    it('take a new title', async () => {
        const { popup, row, act: choose } = await history();
        await within(popup).findByText('Slow pages');
        await choose('Slow pages', 'Rename');
        const dialog = await screen.findByRole('dialog', { name: 'Rename' });
        fireEvent.input(within(dialog).getByRole('textbox', { name: 'Title' }), { target: { value: 'Page speed' } });
        fireEvent.click(within(dialog).getByRole('button', { name: 'Rename' }));
        await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Rename' })).toBeNull());
        expect(row(/^Page speed/)).toBeTruthy();
    });

    it('go once the user confirms, and the open one leaves an empty thread', async () => {
        localStorage.setItem(kept, 'c1');
        const { popup, row, act: choose } = await history();
        await screen.findByText('Asked in c1');
        await within(popup).findByText(LONG);
        await choose(LONG, 'Delete');
        const dialog = await screen.findByRole('alertdialog', { name: `Delete ${LONG}?` });
        expect(conversations).toHaveLength(3);
        await act(async () => void fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' })));
        await waitFor(() => expect(screen.queryByText('Asked in c1')).toBeNull());
        expect(conversations.map(({ id }) => id)).toEqual(['c2', 'c3']);
        expect(localStorage.getItem(kept)).toBeNull();
        expect(announce).toHaveBeenCalledWith('Conversation deleted');
        await waitFor(() => expect(document.activeElement).toBe(row(/^Slow pages/)));
    });

    it('say that there are none, that they failed to load, and that one is gone', async () => {
        const gone = conversations;
        failing = true;
        const { popup } = await history();
        expect((await within(popup).findByRole('alert')).textContent).toBe("Couldn't load your conversations");
        failing = false;
        fireEvent.click(within(popup).getByRole('button', { name: 'Try again' }));
        const row = await within(popup).findByRole('button', { name: /^Slow pages/ });
        expect(within(popup).queryByRole('alert')).toBeNull();
        conversations = [];
        fireEvent.click(row);
        expect(await screen.findByText('This conversation was deleted')).toBeTruthy();
        expect(localStorage.getItem(kept)).toBeNull();
        expect(gone).toHaveLength(3);

        fireEvent.click(screen.getByRole('button', { name: 'Conversations' }));
        expect(await screen.findByText('No conversations yet')).toBeTruthy();
    });
});
