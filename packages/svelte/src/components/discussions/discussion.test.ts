// @vitest-environment jsdom
import type { DiscussionMessage as Message } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DiscussionButton from '@/components/discussions/discussion-button.svelte';
import DiscussionMessage from '@/components/discussions/discussion-message.svelte';
import DiscussionSheet from '@/components/discussions/discussion-sheet.svelte';
import { english } from '@/test/catalog';
import { page } from '@/test/page.svelte';

const requests = vi.hoisted(() => ({
    fetchThread: vi.fn(),
    fetchLoaded: vi.fn(),
    postMessage: vi.fn(),
    deleteMessage: vi.fn(),
    askAgain: vi.fn(),
    searchMentionUsers: vi.fn(),
    announce: vi.fn(),
}));

vi.mock('@inertiajs/svelte', async (original) => ({
    ...(await original<typeof import('@inertiajs/svelte')>()),
    usePage: () => page,
    usePoll: () => ({ start: vi.fn(), stop: vi.fn() }),
}));

vi.mock('@halogenhq/core/discussions', async (original) => ({
    ...(await original<typeof import('@halogenhq/core/discussions')>()),
    fetchThread: requests.fetchThread,
    fetchLoaded: requests.fetchLoaded,
    postMessage: requests.postMessage,
    deleteMessage: requests.deleteMessage,
    askAgain: requests.askAgain,
    searchMentionUsers: requests.searchMentionUsers,
}));

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce: requests.announce,
}));

afterEach(cleanup);
const scrolledTo: Array<string | undefined> = [];
beforeEach(() => {
    scrolledTo.length = 0;
    // jsdom lays nothing out, so everything is in view and nothing scrolls.
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 100, 100));
    Element.prototype.scrollIntoView = function () {
        scrolledTo.push((this as HTMLElement).dataset.message);
    };
    vi.clearAllMocks();
    showPage('/admin/posts/1', {
        panel: { path: '/admin', locale: 'en', catalogUrl: english, timezone: 'UTC' },
        auth: { user: { id: 1 } },
    });
});

function message(props: Partial<Message> = {}): Message {
    return {
        id: '01K7XRWX0E4CMFRGZ8F5T0XFJN',
        author: { id: 2, name: 'Minh Nguyen' },
        bodyHtml: '<p>Cut the intro?</p>',
        createdAt: '2026-12-08T10:00:00Z',
        ...props,
    };
}

describe('DiscussionButton', () => {
    it('counts the unread messages after its label', async () => {
        requests.fetchThread.mockResolvedValue({ unread: 3 });
        await render(() =>
            part(DiscussionButton, {
                discussion: { url: '/admin/posts/1/discussion', latest: '01K7XRWX0E4CMFRGZ8F5T0XFJN' },
            }),
        );
        const button = await screen.findByRole('button', { name: 'Discussion, 3 unread messages' });
        const count = button.lastElementChild!;
        expect(textOf(count)).toBe('3');
    });
});

describe('DiscussionMessage', () => {
    it('shows a <script> in a message as the text it is', async () => {
        // The server renders raw HTML in Markdown as text, which this is.
        const { container } = await render(() =>
            part(DiscussionMessage, { message: message({ bodyHtml: '<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>' }) }),
        );
        expect(screen.getByText('<script>alert(1)</script>')).toBeTruthy();
        expect(container.querySelector('script')).toBeNull();
    });

    it('drops a javascript: link, and a script, that reached the page', async () => {
        const { container } = await render(() =>
            part(DiscussionMessage, {
                message: message({
                    bodyHtml: '<p><a href="javascript:alert(1)">click</a><script>alert(2)</script></p>',
                }),
            }),
        );
        const link = screen.getByText('click');
        expect(link.getAttribute('href')).toBeNull();
        expect(container.querySelector('script')).toBeNull();
    });

    it("keeps a deleted message's place without its text", async () => {
        await render(() => part(DiscussionMessage, { message: message({ deleted: true, bodyHtml: '' }) }));
        expect(screen.getByText('This message was deleted')).toBeTruthy();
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
        await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        expect(await screen.findByText('Cut the intro?')).toBeTruthy();
        expect(textOf(screen.getByRole('list', { name: '1 reply' }))).toContain('Yes');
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
        await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        expect(await screen.findByText('No messages yet')).toBeTruthy();
        const composer = screen.getByRole('textbox', { name: 'Message' });
        await fireEvent.input(composer, { target: { value: 'Ship it' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        await tick();
        expect(requests.postMessage).toHaveBeenCalledWith(discussion.url, {
            body: 'Ship it',
            parentId: null,
            mentions: [],
        });
        expect(await screen.findByText('Ship it')).toBeTruthy();
        expect(document.activeElement).toBe(composer);
        expect((composer as HTMLTextAreaElement).value).toBe('');
        expect(screen.getByText("9 wasn't notified, because they can't see this").getAttribute('role')).toBe('status');
        expect(requests.announce).toHaveBeenLastCalledWith('Message sent');
    });

    it('keeps the focus on a message as its editor, its question or its text goes', async () => {
        const own = message({ isOwn: true, body: 'Cut the intro?', canEdit: true, canDelete: true });
        requests.fetchLoaded.mockResolvedValue({ messages: [own], unread: 0, canPost: true });
        requests.deleteMessage.mockResolvedValue(undefined);
        await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        await screen.findByText('Cut the intro?');
        const shown = screen.getByRole('article', { name: 'You' });
        const question = () => screen.queryByRole('group', { name: 'Delete this message? Its replies stay.' });
        const press = async (name: string) => {
            const button = within(question() ?? shown.parentElement!).getByRole('button', { name });
            button.focus();
            await fireEvent.click(button);
        };
        const focused = () => document.activeElement;
        for (const action of ['Reply', 'Edit', 'Delete']) {
            await press(action);
            if (action === 'Delete') {
                expect(question()).toBeTruthy();
                expect(focused()).toBe(within(question()!).getByRole('button', { name: 'Cancel' }));
            }
            await press('Cancel');
            await waitFor(() => expect(focused()).toBe(within(shown).getByRole('button', { name: action })));
        }
        await press('Delete');
        await press('Delete');
        await waitFor(() => expect(focused()).toBe(shown));
        expect(requests.announce).toHaveBeenCalledWith('This message was deleted');
    });

    it("reads out the others' new messages as the discussion reloads", async () => {
        requests.fetchLoaded.mockResolvedValueOnce({ messages: [message()], unread: 0, canPost: true });
        const { rerender } = await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        await screen.findByText('Cut the intro?');
        expect(requests.announce).not.toHaveBeenCalled();

        requests.fetchLoaded.mockResolvedValueOnce({
            messages: [message(), message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJR', bodyHtml: '<p>Done</p>' })],
            unread: 0,
            canPost: true,
        });
        await rerender(() => part(DiscussionSheet, { discussion: { ...discussion }, seenKey: 'seen' }));
        await screen.findByText('Done');
        await waitFor(() => expect(requests.announce).toHaveBeenCalledWith('New message from Minh Nguyen'));
    });

    it('shows an edit or a delete of a message that an older page brought, as the discussion reloads', async () => {
        const old = message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJA', bodyHtml: '<p>Keep the benchmarks</p>' });
        const gone = message({ id: '01K7XRWX0E4CMFRGZ8F5T0XFJB', bodyHtml: '<p>Typo in the title</p>' });
        requests.fetchLoaded.mockResolvedValueOnce({ messages: [message()], before: message().id, canPost: true });
        const { rerender } = await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        await screen.findByText('Cut the intro?');
        expect(requests.fetchLoaded).toHaveBeenLastCalledWith(discussion.url, null, expect.anything());

        requests.fetchThread.mockResolvedValueOnce({ messages: [old, gone], canPost: true });
        await fireEvent.click(screen.getByRole('button', { name: 'Load older messages' }));
        await tick();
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
        await rerender(() => part(DiscussionSheet, { discussion: { ...discussion }, seenKey: 'seen' }));
        await screen.findByText('Cut the benchmarks');
        expect(requests.fetchLoaded).toHaveBeenLastCalledWith(discussion.url, old.id, expect.anything());
        expect(screen.queryByText('Typo in the title')).toBeNull();
        expect(screen.queryByText('Keep the benchmarks')).toBeNull();
    });
});

describe("the assistant's answers", () => {
    const discussion = { url: '/admin/posts/1/discussion', canPost: true, latest: '01K7XRWX0E4CMFRGZ8F5T0XFJN' };
    const assistant = { reads: ['Title', 'Excerpt'] };
    const answer = (status: 'running' | 'completed' | 'failed', props: Partial<Message> = {}): Message =>
        message({
            id: '01K7XRWX0E4CMFRGZ8F5T0XFJP',
            bodyHtml: '',
            answer: { status, ...(status === 'completed' && { read: { fields: ['Title', 'Excerpt'], messages: 7 } }) },
            ...props,
        });

    async function passesAxe() {
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    }

    it('names who asked and what it read, and draws no image, no link out of the panel and no mention', async () => {
        const body =
            'Cut the **intro**, @Minh Nguyen. ![pixel](https://evil.test/p.png) [out](https://evil.test) [in](/admin/posts/2)';
        await render(() =>
            part(DiscussionMessage, { message: answer('completed', { body, canDelete: true }), hasActions: true }),
        );
        await vi.dynamicImportSettled();
        await tick();
        const shown = screen.getByRole('article', { name: 'Assistant, asked by Minh Nguyen' });
        expect(shown.querySelector('strong')?.textContent).toBe('intro');
        expect(shown.querySelector('img')).toBeNull();
        expect(screen.getAllByRole('link').map((link) => link.getAttribute('href'))).toEqual(['/admin/posts/2']);
        expect(shown.textContent).toContain('@Minh Nguyen');
        expect(screen.getByText('Read 7 messages, Title, and Excerpt.')).toBeTruthy();
        await passesAxe();
    });

    it('shows whom a running one answers, with Stop for those who may', async () => {
        const onDelete = vi.fn();
        const { rerender } = await render(() =>
            part(DiscussionMessage, { message: answer('running'), hasActions: true, onDelete }),
        );
        expect(screen.getByText('The assistant is answering Minh Nguyen')).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
        await rerender(() =>
            part(DiscussionMessage, {
                message: answer('running', { isOwn: true, canDelete: true }),
                hasActions: true,
                onDelete,
            }),
        );
        expect(screen.getByText('The assistant is answering you')).toBeTruthy();
        await passesAxe();
        await fireEvent.click(screen.getByRole('button', { name: 'Stop' }));
        expect(onDelete).toHaveBeenCalledOnce();
    });

    it('asks, shows the answer running, and announces it as it comes, each in view', async () => {
        requests.fetchLoaded.mockResolvedValueOnce({ messages: [], canPost: true, assistant });
        requests.postMessage.mockResolvedValue({
            message: message({ isOwn: true, bodyHtml: '<p>@Assistant ready?</p>' }),
            unnotified: [],
        });
        const { rerender } = await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        await fireEvent.click(await screen.findByRole('button', { name: 'Ask the assistant' }));
        const composer = screen.getByRole<HTMLTextAreaElement>('textbox', { name: 'Message' });
        await fireEvent.input(composer, { target: { value: `${composer.value}ready?` } });
        const asked = message({ isOwn: true, bodyHtml: '<p>@Assistant ready?</p>' });
        requests.fetchLoaded.mockResolvedValueOnce({
            messages: [asked, answer('running', { isOwn: true, canDelete: true })],
            canPost: true,
            assistant: { ...assistant, isAnswering: true },
        });
        await fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        await tick();
        expect(requests.postMessage).toHaveBeenCalledWith(discussion.url, {
            body: '@Assistant ready?',
            parentId: null,
            mentions: [],
            asksAssistant: true,
        });
        expect(await screen.findByText('The assistant is answering you')).toBeTruthy();
        expect(requests.announce).toHaveBeenLastCalledWith('The assistant is answering');
        await waitFor(() => expect(scrolledTo).toEqual([message().id, answer('running').id]));

        requests.fetchLoaded.mockResolvedValueOnce({
            messages: [asked, answer('completed', { isOwn: true, body: 'Almost.' })],
            canPost: true,
            assistant,
        });
        await rerender(() => part(DiscussionSheet, { discussion: { ...discussion }, seenKey: 'seen' }));
        expect(await screen.findByText('Almost.')).toBeTruthy();
        expect(requests.announce).toHaveBeenLastCalledWith('The assistant answered');
        await waitFor(() => expect(scrolledTo).toHaveLength(3));
    });

    it("keeps the question over a limit, under the server's words", async () => {
        requests.fetchLoaded.mockResolvedValue({ messages: [], canPost: true, assistant });
        requests.postMessage.mockRejectedValue(
            new HttpResponseError('Too many', {
                status: 429,
                headers: {},
                data: JSON.stringify({ message: "You've asked the assistant enough today." }),
            }),
        );
        await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        await fireEvent.click(await screen.findByRole('button', { name: 'Ask the assistant' }));
        const composer = screen.getByRole<HTMLTextAreaElement>('textbox', { name: 'Message' });
        await fireEvent.input(composer, { target: { value: '@Assistant ready?' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        await tick();
        expect((await screen.findByRole('alert')).textContent?.replace(/\s+/g, ' ')).toBe(
            "You've asked the assistant enough today. Remove @Assistant to post the message without a question.",
        );
        expect(composer.value).toBe('@Assistant ready?');
        await passesAxe();
        await fireEvent.click(screen.getByRole('button', { name: 'Ask the assistant' }));
        expect(composer.value).toBe('ready?');
        expect(screen.queryByRole('alert')).toBeNull();
    });

    it('tries a failed one again, or removes it, and gives the focus to the composer', async () => {
        const failed = answer('failed', { isOwn: true, canDelete: true });
        requests.fetchLoaded.mockResolvedValue({ messages: [message(), failed], canPost: true, assistant });
        requests.askAgain.mockResolvedValue({ message: message(), unnotified: [] });
        requests.deleteMessage.mockResolvedValue(undefined);
        await render(() => part(DiscussionSheet, { discussion, seenKey: 'seen' }));
        expect(await screen.findByText("The assistant couldn't answer. Only you can see this.")).toBeTruthy();
        await passesAxe();
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        await tick();
        expect(requests.askAgain).toHaveBeenCalledWith(discussion.url, failed.id);
        requests.fetchLoaded.mockResolvedValue({ messages: [message()], canPost: true, assistant });
        await fireEvent.click(screen.getByRole('button', { name: 'Remove' }));
        await tick();
        expect(requests.deleteMessage).toHaveBeenCalledWith(discussion.url, failed.id);
        await waitFor(() => expect(screen.queryByText(/couldn't answer/)).toBeNull());
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
    });
});
