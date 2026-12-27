// @vitest-environment jsdom
import { screen, waitFor } from '@testing-library/svelte';
import { box, cleanup, render } from '@/test/draw.svelte';
import { component, part } from '@/test/parts';
import type { DiscussionAssistant } from '@halogenhq/core';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DiscussionComposer from '@/components/discussions/discussion-composer.svelte';

const requests = vi.hoisted(() => ({ searchMentionUsers: vi.fn() }));

vi.mock('@halogenhq/core/discussions', async (original) => ({
    ...(await original<typeof import('@halogenhq/core/discussions')>()),
    searchMentionUsers: requests.searchMentionUsers,
}));

// jsdom's events aren't trusted, so the text field's adapter reports what user-event types as a program's edit, which
// never opens the menu. In a browser a person's typing is trusted; here the adapter reports it as theirs.
vi.mock('@ui-sdk/svelte/trigger-menu', async (original) => {
    const menu = await original<typeof import('@ui-sdk/svelte/trigger-menu')>();
    return {
        ...menu,
        textFieldAdapter: (element: HTMLTextAreaElement) => {
            const adapter = menu.textFieldAdapter(element);
            return Object.assign(Object.create(adapter) as typeof adapter, {
                subscribe: (listener: Parameters<typeof adapter.subscribe>[0]) =>
                    adapter.subscribe((change) =>
                        listener(change.type === 'input' ? { ...change, user: true } : change),
                    ),
            });
        },
    };
});

afterEach(cleanup);
beforeEach(() => {
    vi.clearAllMocks();
    requests.searchMentionUsers.mockImplementation(async (_url: string, search: string) =>
        [
            { id: 2, name: 'Minh Nguyen' },
            { id: 3, name: 'Mia Lund' },
        ].filter((user) => user.name.toLowerCase().includes(search.toLowerCase())),
    );
});

type Send = (body: string, mentions: Array<number | string>) => Promise<boolean>;
type Props = {
    send: Send;
    assistant?: DiscussionAssistant & { label: string; onAskPrivately?: (question: string) => void };
};

const Composer = component((props: Props) => {
    const value = box('');
    return () =>
        part(DiscussionComposer, {
            url: '/admin/posts/1/discussion',
            get value() {
                return value.current;
            },
            set value(next) {
                value.current = next;
            },
            send: props.send,
            assistant: props.assistant,
            label: 'Message',
            placeholder: 'Write a message',
            submitLabel: 'Send',
        });
});

const assistant = { reads: ['Title', 'Stage'], label: 'post' };

describe('DiscussionComposer', () => {
    it('mentions a user the server finds after @, inserts the name, and sends whom it mentions', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => part(Composer, { send }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.click(box);
        expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true');
        await user.keyboard('Ask @mi');
        expect(await screen.findByRole('option', { name: 'Minh Nguyen' })).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Mia Lund' })).toBeTruthy();
        expect(requests.searchMentionUsers).toHaveBeenLastCalledWith(
            '/admin/posts/1/discussion',
            'mi',
            expect.any(AbortSignal),
        );
        await user.keyboard('{ArrowDown}{ArrowUp}{Enter}');
        await waitFor(() => expect((box as HTMLTextAreaElement).value).toBe('Ask @Minh Nguyen '));
        expect(document.activeElement).toBe(box);
        await user.keyboard('{Control>}{Enter}{/Control}');
        await waitFor(() =>
            expect(send).toHaveBeenCalledWith('Ask @Minh Nguyen', [2], [{ id: 2, name: 'Minh Nguyen' }], false),
        );
    });

    it('closes the list on Escape, keeps the text, and leaves Enter to the text box', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => part(Composer, { send }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.click(box);
        await user.keyboard('@mi');
        await screen.findByRole('option', { name: 'Minh Nguyen' });
        await user.keyboard('{Escape}');
        await waitFor(() => expect(screen.queryByRole('option', { name: 'Minh Nguyen' })).toBeNull());
        await user.keyboard('a');
        expect((box as HTMLTextAreaElement).value).toBe('@mia');
        expect(screen.queryByRole('option')).toBeNull();
        expect(send).not.toHaveBeenCalled();
    });

    it('says when nobody who can see the discussion matches', async () => {
        const user = userEvent.setup();
        await render(() => part(Composer, { send: vi.fn(async () => true) }));
        await user.click(screen.getByRole('textbox', { name: 'Message' }));
        await user.keyboard('@zz');
        expect(await screen.findByText('No match among people who can see this')).toBeTruthy();
    });

    it('offers the assistant first after @, and says what it reads and who sees the answer before it posts', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => part(Composer, { send, assistant }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.click(box);
        await user.keyboard('@');
        await screen.findByRole('option', { name: 'Assistant' });
        expect(screen.getAllByRole('option').map((option) => option.textContent?.trim())).toEqual([
            'Assistant',
            'Minh Nguyen',
            'Mia Lund',
        ]);
        await user.keyboard('{Enter}');
        await waitFor(() => expect((box as HTMLTextAreaElement).value).toBe('@Assistant '));
        const lines = document.getElementById(box.getAttribute('aria-describedby')!)!;
        expect(lines.textContent).toBe(
            'It reads this discussion, Title, and Stage. Everyone who can open this post sees the answer.',
        );
        await user.keyboard('is it ready?{Control>}{Enter}{/Control}');
        await waitFor(() => expect(send).toHaveBeenCalledWith('@Assistant is it ready?', [], [], true));
    });

    it('asks with the button too, takes the question back, and hands it to the side panel', async () => {
        const user = userEvent.setup();
        const onAskPrivately = vi.fn();
        await render(() => part(Composer, { send: vi.fn(), assistant: { ...assistant, onAskPrivately } }));
        const box = screen.getByRole<HTMLTextAreaElement>('textbox', { name: 'Message' });
        await user.type(box, 'Is it ready?');
        expect(screen.queryByRole('button', { name: 'Ask privately' })).toBeNull();
        const ask = screen.getByRole('button', { name: 'Ask the assistant' });
        await user.click(ask);
        expect(box.value).toBe('@Assistant Is it ready?');
        expect(ask.getAttribute('aria-pressed')).toBe('true');
        expect(document.activeElement).toBe(box);
        await user.click(screen.getByRole('button', { name: 'Ask privately' }));
        expect(onAskPrivately).toHaveBeenCalledExactlyOnceWith('Is it ready?');
        await user.click(ask);
        expect(box.value).toBe('Is it ready?');
        expect(screen.queryByText(/It reads/)).toBeNull();
    });

    it('holds a question while the assistant answers, and a plain message goes', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => part(Composer, { send, assistant: { ...assistant, isAnswering: true } }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await user.type(box, 'And the cover?');
        const ask = screen.getByRole('button', { name: 'Ask the assistant' });
        await user.click(ask);
        expect(screen.getByText("The assistant is still answering here. Ask when it's done.")).toBeTruthy();
        await user.keyboard('{Control>}{Enter}{/Control}');
        expect(send).not.toHaveBeenCalled();
        await user.click(ask);
        await user.keyboard('{Control>}{Enter}{/Control}');
        await waitFor(() => expect(send).toHaveBeenCalledWith('And the cover?', [], [], false));
    });

    it('offers nothing of the assistant to a reader who may not ask', async () => {
        const user = userEvent.setup();
        const send = vi.fn(async () => true);
        await render(() => part(Composer, { send }));
        expect(screen.queryByRole('button', { name: 'Ask the assistant' })).toBeNull();
        await user.click(screen.getByRole('textbox', { name: 'Message' }));
        await user.keyboard('@Assis');
        await screen.findByText('No match among people who can see this');
        expect(screen.queryByRole('option')).toBeNull();
        await user.keyboard('{Escape}tant?{Control>}{Enter}{/Control}');
        await waitFor(() => expect(send).toHaveBeenCalledWith('@Assistant?', [], [], false));
    });
});
