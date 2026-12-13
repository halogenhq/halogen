// @vitest-environment jsdom
import type { DiscussionMessage as Message } from '@halogenhq/core';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import axe from 'axe-core';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { DiscussionButton } from '@/components/discussions/discussion-button';
import { DiscussionMessage } from '@/components/discussions/discussion-message';
import { DiscussionSheet } from '@/components/discussions/discussion-sheet';

const requests = vi.hoisted(() => ({
    fetchThread: vi.fn(),
    fetchLoaded: vi.fn(),
    postMessage: vi.fn(),
    searchMentionUsers: vi.fn(),
    announce: vi.fn(),
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        url: '/admin/posts/1',
        props: { panel: { locale: 'en', timezone: 'UTC' }, translations, auth: { user: { id: 1 } } },
    }),
    useRemember: (initial: unknown) => useState(initial),
    usePoll: () => ({ start: vi.fn(), stop: vi.fn() }),
}));

vi.mock('@halogenhq/core/discussions', async (original) => ({
    ...(await original<typeof import('@halogenhq/core/discussions')>()),
    fetchThread: requests.fetchThread,
    fetchLoaded: requests.fetchLoaded,
    postMessage: requests.postMessage,
    searchMentionUsers: requests.searchMentionUsers,
}));

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce: requests.announce,
}));

afterEach(cleanup);
beforeEach(() => vi.clearAllMocks());

function message(props: Partial<Message> = {}): Message {
    return {
        id: '01K7XRWX0E4CMFRGZ8F5T0XFJN',
        author: { id: 2, name: 'Minh Nguyen' },
        bodyHtml: '<p>Cut the intro?</p>',
        createdAt: '2026-12-08T10:00:00Z',
        ...props,
    };
}

// P72 audits 3 and 7: the header's Discussion button is a header control's height, and its count a status badge.
describe('DiscussionButton', () => {
    it("takes the header's control height and counts the unread messages in a status badge", async () => {
        requests.fetchThread.mockResolvedValue({ unread: 3 });
        render(
            <DiscussionButton
                discussion={{ url: '/admin/posts/1/discussion', latest: '01K7XRWX0E4CMFRGZ8F5T0XFJN' }}
            />,
        );
        const button = await screen.findByRole('button', { name: 'Discussion, 3 unread messages' });
        expect(button.className.split(' ')).toEqual(
            expect.arrayContaining(['h-control', 'max-sm:min-w-control', 'bg-card', 'dark:bg-transparent']),
        );
        const count = button.lastElementChild!;
        expect(count.textContent).toBe('3');
        expect(count.className.split(' ')).toContain('status-badge');
        expect(count.hasAttribute('data-slot')).toBe(false);
    });
});

describe('DiscussionMessage', () => {
    it('shows a <script> in a message as the text it is', () => {
        // The server renders raw HTML in Markdown as text, which this is.
        const { container } = render(
            <DiscussionMessage message={message({ bodyHtml: '<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>' })} />,
        );
        expect(screen.getByText('<script>alert(1)</script>')).toBeTruthy();
        expect(container.querySelector('script')).toBeNull();
    });

    it('drops a javascript: link, and a script, that reached the page', () => {
        const { container } = render(
            <DiscussionMessage
                message={message({
                    bodyHtml: '<p><a href="javascript:alert(1)">click</a><script>alert(2)</script></p>',
                })}
            />,
        );
        const link = screen.getByText('click');
        expect(link.getAttribute('href')).toBeNull();
        expect(container.querySelector('script')).toBeNull();
    });

    it("keeps a deleted message's place without its text", () => {
        render(<DiscussionMessage message={message({ deleted: true, bodyHtml: '' })} />);
        expect(screen.getByText('This message was deleted.')).toBeTruthy();
    });
});

describe('DiscussionSheet', () => {
    const discussion = { url: '/admin/posts/1/discussion', canPost: true, latest: '01K7XRWX0E4CMFRGZ8F5T0XFJN' };

    it('groups replies under their message, and passes axe', async () => {
        requests.fetchLoaded.mockResolvedValue({
            messages: [
                message(),
                message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJP', parentId: message().id, bodyHtml: '<p>Yes</p>' }),
            ],
            unread: 0,
            canPost: true,
        });
        render(<DiscussionSheet discussion={discussion} seenKey="seen" onClose={() => {}} />);
        expect(await screen.findByText('Cut the intro?')).toBeTruthy();
        expect(screen.getByRole('list', { name: '1 reply' }).textContent).toContain('Yes');
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });

    it('sends a message, keeps the focus in the composer, and says whom a mention did not notify', async () => {
        requests.fetchLoaded.mockResolvedValue({ messages: [], unread: 0, canPost: true });
        requests.postMessage.mockResolvedValue({
            message: message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJQ', isOwn: true, bodyHtml: '<p>Ship it</p>' }),
            unnotified: [9],
        });
        render(<DiscussionSheet discussion={discussion} seenKey="seen" onClose={() => {}} />);
        expect(await screen.findByText('No messages yet')).toBeTruthy();
        const composer = screen.getByRole('textbox', { name: 'Message' });
        fireEvent.change(composer, { target: { value: 'Ship it' } });
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Send' })));
        expect(requests.postMessage).toHaveBeenCalledWith(discussion.url, {
            body: 'Ship it',
            parentId: null,
            mentions: [],
        });
        expect(await screen.findByText('Ship it')).toBeTruthy();
        expect(document.activeElement).toBe(composer);
        expect((composer as HTMLTextAreaElement).value).toBe('');
        expect(screen.getByText("9 wasn't notified, because they can't see this.").getAttribute('role')).toBe('status');
    });

    it("reads out the others' new messages as the discussion reloads", async () => {
        requests.fetchLoaded.mockResolvedValueOnce({ messages: [message()], unread: 0, canPost: true });
        const { rerender } = render(<DiscussionSheet discussion={discussion} seenKey="seen" onClose={() => {}} />);
        await screen.findByText('Cut the intro?');
        expect(requests.announce).not.toHaveBeenCalled();

        requests.fetchLoaded.mockResolvedValueOnce({
            messages: [message(), message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJR', bodyHtml: '<p>Done</p>' })],
            unread: 0,
            canPost: true,
        });
        rerender(<DiscussionSheet discussion={{ ...discussion }} seenKey="seen" onClose={() => {}} />);
        await screen.findByText('Done');
        await waitFor(() => expect(requests.announce).toHaveBeenCalledWith('New message from Minh Nguyen'));
    });

    it('shows an edit or a delete of a message that an older page brought, as the discussion reloads', async () => {
        const old = message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJA', bodyHtml: '<p>Keep the benchmarks</p>' });
        const gone = message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJB', bodyHtml: '<p>Typo in the title</p>' });
        requests.fetchLoaded.mockResolvedValueOnce({ messages: [message()], before: message().id, canPost: true });
        const { rerender } = render(<DiscussionSheet discussion={discussion} seenKey="seen" onClose={() => {}} />);
        await screen.findByText('Cut the intro?');
        expect(requests.fetchLoaded).toHaveBeenLastCalledWith(discussion.url, null, expect.anything());

        requests.fetchThread.mockResolvedValueOnce({ messages: [old, gone], canPost: true });
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Load older messages' })));
        expect(requests.fetchThread).toHaveBeenCalledWith(discussion.url, { before: message().id });
        await screen.findByText('Typo in the title');

        requests.fetchLoaded.mockResolvedValueOnce({
            messages: [
                { ...old, bodyHtml: '<p>Cut the benchmarks</p>', editedAt: '2026-12-08T11:00:00Z' },
                { ...gone, deleted: true, bodyHtml: '' },
                message(),
            ],
            canPost: true,
        });
        rerender(<DiscussionSheet discussion={{ ...discussion }} seenKey="seen" onClose={() => {}} />);
        await screen.findByText('Cut the benchmarks');
        expect(requests.fetchLoaded).toHaveBeenLastCalledWith(discussion.url, old.id, expect.anything());
        expect(screen.queryByText('Typo in the title')).toBeNull();
        expect(screen.queryByText('Keep the benchmarks')).toBeNull();
    });
});
