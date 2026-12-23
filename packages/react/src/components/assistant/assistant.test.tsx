// @vitest-environment jsdom
import { userStorageKey, type ConversationMessage, type ToolMessagePart, type ToolSummary } from '@halogenhq/core';
import { offerContext } from '@halogenhq/core/assistant-context';
import { http, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import axe from 'axe-core';
import { useState, type ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Assistant } from '@/components/assistant/assistant';
import { AssistantButton, AssistantOwner, reachAssistant } from '@/components/assistant/assistant-button';
import { Composer } from '@/components/assistant/composer';
import { Message } from '@/components/assistant/message';
import { ProposalCard } from '@/components/assistant/proposal-card';
import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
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

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        component: 'Halogen/Resources/Index',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english }, auth: { user: { id: 1 } } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    announce.mockClear();
});

function composer(props: Partial<Parameters<typeof Composer>[0]> = {}) {
    const handlers = { onSend: vi.fn(), onStop: vi.fn(), onRetry: vi.fn() };
    render(<Composer status={undefined} reading={false} {...handlers} {...props} />);
    return { ...handlers, box: screen.getByRole('textbox', { name: 'Message' }) };
}

describe('the composer', () => {
    it('sends with Enter, but breaks the line with Shift and waits while an input method composes', () => {
        const { onSend, box } = composer();
        fireEvent.change(box, { target: { value: 'What waits for review?' } });
        fireEvent.keyDown(box, { key: 'Enter', shiftKey: true });
        fireEvent.keyDown(box, { key: 'Enter', isComposing: true });
        expect(onSend).not.toHaveBeenCalled();
        fireEvent.keyDown(box, { key: 'Enter' });
        expect(onSend).toHaveBeenCalledExactlyOnceWith('What waits for review?', []);
        expect((box as HTMLTextAreaElement).value).toBe('');
    });

    it("labels a phone's return key Send, since it sends", () => {
        expect(composer().box.getAttribute('enterkeyhint')).toBe('send');
    });

    it("shares the page's own reference until the user takes it off, and a selection once the user turns it on", () => {
        const withdraw = [
            offerContext({
                type: 'list',
                label: 'Posts',
                read: () => ({ type: 'list', resource: 'posts', query: '' }),
            }),
            offerContext({
                type: 'selection',
                label: '2 posts',
                read: () => ({ type: 'selection', resource: 'posts', selection: { keys: ['1', '2'] } }),
            }),
        ];
        const { onSend, box } = composer();
        const chips = screen.getByRole('group', { name: 'Shared with the message' });
        expect(chips.querySelectorAll('[aria-pressed="true"]')).toHaveLength(1);
        fireEvent.click(screen.getByRole('button', { name: '2 posts' }));
        fireEvent.click(screen.getByRole('button', { name: 'Posts' }));
        fireEvent.change(box, { target: { value: 'Publish them' } });
        fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        expect(onSend.mock.lastCall![1]).toEqual([
            { type: 'selection', resource: 'posts', selection: { keys: ['1', '2'] } },
        ]);
        withdraw.forEach((stop) => stop());
    });

    it('marks a shared chip with a check, which tells it apart by more than its fill', () => {
        const withdraw = offerContext({
            type: 'list',
            label: 'Posts',
            read: () => ({ type: 'list', resource: 'posts', query: '' }),
        });
        composer();
        const chip = screen.getByRole('button', { name: 'Posts' });
        expect(chip.querySelector('.lucide-check')?.getAttribute('aria-hidden')).toBe('true');
        fireEvent.click(chip);
        expect(chip.querySelector('.lucide-check')).toBeNull();
        withdraw();
    });

    it('keeps a form off for the next form that a visit shows, though the first was on', () => {
        const form = (key: string) => ({
            type: 'form' as const,
            resource: 'posts',
            key,
            label: 'This form',
            read: () => ({ type: 'form' as const, resource: 'posts', key, values: { title: key } }),
        });
        const withdraw = offerContext(form('12'));
        const { onSend, box } = composer();
        fireEvent.click(screen.getByRole('button', { name: 'This form' }));
        expect(screen.getByRole('button', { name: 'This form' }).getAttribute('aria-pressed')).toBe('true');
        let next = () => {};
        act(() => {
            withdraw();
            next = offerContext(form('14'));
        });
        expect(screen.getByRole('button', { name: 'This form' }).getAttribute('aria-pressed')).toBe('false');
        fireEvent.change(box, { target: { value: 'Tighten the excerpt' } });
        fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        expect(onSend.mock.lastCall![1]).toEqual([]);
        act(next);
    });

    it('keeps its state line in the accessibility tree while it is empty, so that a state that comes is read', () => {
        composer();
        const line = screen.getByRole('status');
        expect(line.textContent).toBe('');
        expect(line.classList).toContain('empty:sr-only');
        expect(line.classList).not.toContain('empty:hidden');
    });

    it('keeps the focus on its button as Stop turns into Send at the end of the answer', () => {
        const handlers = { onSend: vi.fn(), onStop: vi.fn(), onRetry: vi.fn() };
        const { rerender } = render(<Composer status="running" reading {...handlers} />);
        const stop = screen.getByRole('button', { name: 'Stop' });
        stop.focus();
        rerender(<Composer status="stopped" reading={false} {...handlers} />);
        const send = screen.getByRole('button', { name: 'Send' });
        expect(document.activeElement).toBe(send);
        expect(send.getAttribute('aria-disabled')).toBe('true');
        // Its native attribute stays off, so its look follows UI SDK's state.
        expect(send.hasAttribute('data-disabled') && send.classList.contains('data-disabled:opacity-50')).toBe(true);
        fireEvent.click(send);
        expect(handlers.onSend).not.toHaveBeenCalled();
    });

    it('offers Stop while the answer comes, and says when a refused message may go again', () => {
        const working = composer({ reading: true, status: 'running' });
        fireEvent.click(screen.getByRole('button', { name: 'Stop' }));
        expect(working.onStop).toHaveBeenCalledOnce();
        expect(screen.getByRole('status').textContent).toBe('');
        cleanup();

        composer({ failure: { message: 'You have sent 10 messages in a minute.', retryAfter: 42 } });
        expect(screen.getByRole('status').textContent).toBe(
            'You have sent 10 messages in a minute. Try again in 42 seconds.',
        );
    });

    it('sends nothing past the length that the server takes, and says by how much', () => {
        const { onSend, box } = composer();
        fireEvent.change(box, { target: { value: 'x'.repeat(10_002) } });
        expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true');
        expect(screen.getByRole('textbox', { name: 'Message', description: '2 characters too many' })).toBe(box);
        fireEvent.keyDown(box, { key: 'Enter' });
        expect(onSend).not.toHaveBeenCalled();
    });

    it("sits on the panel's surface in dark mode, as the panel's fields do", () => {
        const { box } = composer();
        expect(box.className).toContain('dark:bg-transparent');
        expect(box.className).not.toContain('dark:bg-input/30');
    });

    it('gives the focus back to the page with Escape', () => {
        const heading = document.createElement('h1');
        heading.id = 'halogen-content';
        heading.tabIndex = -1;
        document.body.append(heading);
        const { box } = composer();
        box.focus();
        fireEvent.keyDown(box, { key: 'Escape' });
        expect(document.activeElement).toBe(heading);
        heading.remove();
    });

    it('leaves Escape to the dialog that it lies in over the page, which closes', () => {
        const handlers = { onSend: vi.fn(), onStop: vi.fn(), onRetry: vi.fn() };
        render(
            <div role="dialog" aria-label="Assistant">
                <Composer status={undefined} reading={false} {...handlers} />
            </div>,
        );
        const box = screen.getByRole('textbox', { name: 'Message' });
        box.focus();
        expect(fireEvent.keyDown(box, { key: 'Escape' }), 'the dialog hears Escape').toBe(true);
        expect(document.activeElement).toBe(box);
    });
});

const proposal = (id: string, title: string): ToolMessagePart => ({
    type: 'dynamic-tool',
    toolCallId: `t-${id}`,
    toolName: 'run-action',
    input: {},
    state: 'approval-requested',
    approval: {
        id,
        descriptor: {
            label: 'Publish',
            summary: `Publish “${title}”`,
            expiresAt: '2026-12-17T09:00:00Z',
            records: [{ title }],
            changes: [{ field: 'stage', label: 'Stage', old: 'ready', new: 'published' }],
        },
    },
});

describe('a proposal', () => {
    it("shows the server's words, a field from its old value to the new one, and answers all at once", () => {
        const onAnswer = vi.fn();
        render(
            <ProposalCard
                calls={[proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')]}
                onAnswer={onAnswer}
            />,
        );
        const card = screen.getByRole('region', { name: 'Waiting for your answer' });
        expect(screen.getByText('Publish “Rust in production”').tagName).toBe('P');
        // Each proposal's buttons share their names, so its line describes them.
        expect(screen.getByRole('button', { name: 'Approve', description: 'Publish “Go 1.27”' })).toBeTruthy();
        expect(
            screen.getByRole('button', { name: 'Decline', description: 'Publish “Rust in production”' }),
        ).toBeTruthy();
        expect(card.textContent).toContain('ready → published');
        fireEvent.click(screen.getByRole('button', { name: 'Approve all' }));
        expect(onAnswer).toHaveBeenCalledExactlyOnceWith([
            { id: 'a1', approved: true },
            { id: 'a2', approved: true },
        ]);
    });

    it("keeps each proposal's answer until the last one, and sends them together, as the step goes on once all are answered", () => {
        const onAnswer = vi.fn();
        render(
            <ProposalCard
                calls={[proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')]}
                onAnswer={onAnswer}
            />,
        );
        const [, second] = screen.getAllByRole('button', { name: 'Decline' });
        fireEvent.click(second);
        expect(onAnswer).not.toHaveBeenCalled();
        expect(second.getAttribute('aria-pressed')).toBe('true');
        fireEvent.click(screen.getAllByRole('button', { name: 'Approve' })[0]);
        expect(onAnswer).toHaveBeenCalledExactlyOnceWith([
            { id: 'a1', approved: true },
            { id: 'a2', approved: false },
        ]);
    });

    it("shows what an action runs with under its fields' labels, and the value that a secret field takes", () => {
        const call = proposal('a3', 'Rust in production');
        call.approval!.descriptor = {
            ...call.approval!.descriptor!,
            changes: [{ field: 'api_token', label: 'API token', old: null, new: 'tok_51', masked: true }],
            input: [{ field: 'published_at', label: 'Publish at', value: '2027-01-05T02:00:00Z' }],
        };
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        const card = screen.getByRole('region', { name: 'Waiting for your answer' });
        expect(card.textContent).toContain('Publish at2027-01-05T02:00:00Z');
        expect(card.textContent).toContain('tok_51, over a value that stays hidden');
    });

    it('counts the records that its approval writes beyond those it names', () => {
        const call = proposal('a4', 'First pending comment');
        call.approval!.descriptor = { ...call.approval!.descriptor!, count: 40 };
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        const items = screen.getAllByRole('listitem').map((item) => item.textContent);
        expect(items).toEqual(['First pending comment', 'and 39 more records']);
        // A save says nothing of an undo, which another save gives.
        expect(screen.queryByText('You can undo this.')).toBeNull();
        expect(screen.queryByText("This can't be undone.")).toBeNull();
    });

    it('names its one record in its summary alone, under which it keeps the line that tells it apart', () => {
        render(<ProposalCard calls={[proposal('a6', 'Rust in production')]} onAnswer={vi.fn()} />);
        expect(screen.queryByRole('list')).toBeNull();
        expect(screen.getAllByText(/Rust in production/)).toHaveLength(1);
        cleanup();

        const call = proposal('a7', 'Comment by Thu Ha Nguyen');
        call.approval!.descriptor!.records = [{ title: 'Comment by Thu Ha Nguyen', description: 'Great read.' }];
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        expect(screen.queryByRole('list')).toBeNull();
        expect(screen.getByText('Great read.')).toBeTruthy();
    });

    it("opens a record by a visit, which keeps the panel's state", () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const call = proposal('a8', 'Rust in production');
        call.approval!.descriptor = {
            ...call.approval!.descriptor!,
            summary: 'Publish 2 posts',
            records: [
                { title: 'Rust in production', url: '/admin/posts/1' },
                { title: 'Go 1.27', url: '/admin/posts/2' },
            ],
        };
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        fireEvent.click(screen.getByRole('link', { name: 'Go 1.27' }));
        expect(visit.mock.calls[0][0]).toBe('/admin/posts/2');
        visit.mockRestore();
    });

    it('names five records with the line that tells each apart, counts the rest, and says whether it can be undone', () => {
        const call = proposal('a5', 'First pending comment');
        call.approval!.descriptor = {
            label: 'Approve',
            summary: 'Approve 12 comments',
            expiresAt: '2026-12-17T09:00:00Z',
            records: Array.from({ length: 7 }, (_, index) => ({
                title: `Comment by Thu Ha Nguyen ${index + 1}`,
                description: `Line ${index + 1} of the comment`,
            })),
            count: 12,
            undoable: true,
        };
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        const items = screen.getAllByRole('listitem').map((item) => item.textContent);
        expect(items).toHaveLength(6);
        expect(items[0]).toBe('Comment by Thu Ha Nguyen 1Line 1 of the comment');
        expect(items[5]).toBe('and 7 more records');
        expect(screen.getByText('You can undo this.')).toBeTruthy();
        cleanup();

        call.approval!.descriptor = { ...call.approval!.descriptor, undoable: false };
        render(<ProposalCard calls={[call]} onAnswer={vi.fn()} />);
        expect(screen.getByText("This can't be undone.")).toBeTruthy();
    });
});

describe('a message', () => {
    it("gives the focus to the line that takes the card's place once the user answers it", () => {
        const waiting: ConversationMessage = {
            id: 'm4',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'awaitingApproval' },
            parts: [proposal('a1', 'Rust in production')],
        };
        function Answering() {
            const [message, setMessage] = useState(waiting);
            return (
                <Message
                    message={message}
                    conversation="c1"
                    conversationsUrl="/c"
                    onAnswer={([{ approved }]) =>
                        setMessage({
                            ...waiting,
                            metadata: { ...waiting.metadata, status: 'running' },
                            parts: waiting.parts.map((part) =>
                                part.type === 'dynamic-tool'
                                    ? {
                                          ...part,
                                          state: 'approval-responded',
                                          approval: { ...part.approval!, approved },
                                      }
                                    : part,
                            ),
                        })
                    }
                />
            );
        }
        render(<Answering />);
        const decline = screen.getByRole('button', { name: 'Decline' });
        decline.focus();
        fireEvent.click(decline);
        expect(screen.queryByRole('region', { name: 'Waiting for your answer' })).toBeNull();
        expect(document.activeElement?.textContent).toBe('You declined: Publish “Rust in production”');
    });

    it("draws the assistant's Markdown with links within the panel alone, and a line for each call", () => {
        const message: ConversationMessage = {
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [
                {
                    type: 'dynamic-tool',
                    toolCallId: 't1',
                    toolName: 'list-records',
                    input: { resource: 'posts' },
                    state: 'output-available',
                    output: { summary: 'Listed 2 posts' },
                },
                {
                    type: 'text',
                    text: '**Two** wait: [one](/admin/posts/1) and [another](https://evil.example)',
                    state: 'done',
                },
            ],
        };
        render(
            <Message
                message={message}
                conversation="c1"
                conversationsUrl="/admin/assistant/conversations"
                onAnswer={() => {}}
            />,
        );
        expect(screen.getByRole('heading', { name: 'Assistant' })).toBeTruthy();
        expect(screen.getByRole('button', { name: /Listed 2 posts/ })).toBeTruthy();
        expect(screen.getByRole('link', { name: 'one' }).getAttribute('href')).toBe('/admin/posts/1');
        expect(screen.queryByRole('link', { name: 'another' })).toBeNull();
        expect(screen.getByText('Two').tagName).toBe('STRONG');
    });

    it('says that the model returned no answer, where a completed answer holds no text and no call', () => {
        const message: ConversationMessage = {
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [{ type: 'text', text: ' ', state: 'done' }],
        };
        render(
            <Message
                message={message}
                conversation="c1"
                conversationsUrl="/admin/assistant/conversations"
                onAnswer={() => {}}
            />,
        );
        expect(screen.getByText('The model returned no answer.')).toBeTruthy();
    });

    it('sets the text after the steps apart from their lines, though it opens with a heading', () => {
        const step = answer('completed').parts[0];
        const text = { type: 'text' as const, text: '## What waits\n\nTwo posts.', state: 'done' as const };
        const message = (parts: ConversationMessage['parts']) => ({ ...answer('completed'), parts });
        const { rerender } = render(
            <Message message={message([step, text])} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />,
        );
        expect(screen.getByRole('heading', { name: 'What waits' }).parentElement!.classList).toContain('mt-2');
        rerender(<Message message={message([text])} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />);
        expect(screen.getByRole('heading', { name: 'What waits' }).parentElement!.classList).not.toContain('mt-2');
    });

    it('opens a step to its arguments as rows, and to their JSON after them', async () => {
        const input = { resource: 'posts', filters: { stage: 'review' }, columns: ['title', 'stage'], search: '' };
        const message: ConversationMessage = {
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [
                {
                    type: 'dynamic-tool',
                    toolCallId: 't1',
                    toolName: 'list-records',
                    input,
                    state: 'output-available',
                    output: { summary: 'Listed 2 posts' },
                },
            ],
        };
        render(
            <Message
                message={message}
                conversation={undefined}
                conversationsUrl="/admin/assistant/conversations"
                onAnswer={() => {}}
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: /Listed 2 posts/ }));
        const terms = await screen.findAllByRole('term');
        expect(terms.map((term) => [term.textContent, term.nextElementSibling?.textContent])).toEqual([
            ['resource', 'posts'],
            ['filters.stage', 'review'],
            ['columns', 'title, stage'],
            ['search', 'Empty'],
        ]);
        const json = screen.getByText('The arguments as JSON');
        expect(terms[0].compareDocumentPosition(json) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(json.nextElementSibling?.tagName).toBe('PRE');
        expect(JSON.parse(json.nextElementSibling!.textContent!)).toEqual(input);
    });

    it("says that a call showed a screen, whose own title heads the screen's card", () => {
        const message: ConversationMessage = {
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [
                {
                    type: 'dynamic-tool',
                    toolCallId: 't1',
                    toolName: 'show-screen',
                    input: {},
                    state: 'output-available',
                    title: 'Show a screen',
                    output: { screen: { title: 'Review desk', url: '/admin/screens/s1', parts: [] } },
                },
            ],
        };
        render(
            <Message
                message={message}
                conversation={undefined}
                conversationsUrl="/admin/assistant/conversations"
                onAnswer={() => {}}
            />,
        );
        expect(screen.getByRole('button', { name: /Showed a screen/ })).toBeTruthy();
        expect(screen.queryByText('Review desk')).toBeNull();
    });

    it('shows the text as it comes, and as Markdown once it ends or its reading stops', () => {
        const message = (state: 'streaming' | 'done'): ConversationMessage => ({
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'running' },
            parts: [{ type: 'text', text: '**Two** wait', state }],
        });
        const drawn = (shown: ConversationMessage, reading: boolean) =>
            render(
                <Message
                    message={shown}
                    reading={reading}
                    conversation="c1"
                    conversationsUrl="/c"
                    onAnswer={() => {}}
                />,
            ).container;
        const streaming = drawn(message('streaming'), true);
        expect(streaming.querySelector('strong')).toBeNull();
        expect(streaming.querySelector('p')?.textContent).toBe('**Two** wait');
        cleanup();
        expect(drawn(message('done'), true).querySelector('strong')?.textContent).toBe('Two');
        cleanup();
        expect(drawn(message('streaming'), false).querySelector('strong')?.textContent).toBe('Two');
    });

    it("offers the Undo of an action that ran in its step, once, and links the step's records", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const message: ConversationMessage = {
            id: 'm2',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [
                {
                    type: 'dynamic-tool',
                    toolCallId: 't2',
                    toolName: 'run-action',
                    input: { resource: 'comments', action: 'approve-selected' },
                    state: 'output-available',
                    output: {
                        summary: 'Approved 2 comments',
                        records: [{ title: 'Great read', url: '/admin/comments/4/edit' }, { title: 'Thanks' }],
                        undo: { action: 'undo', expiresAt: new Date(Date.now() + 60_000).toISOString() },
                        notification: {
                            status: 'success',
                            title: 'Approve: 2 done.',
                            actions: [
                                {
                                    type: 'action',
                                    name: 'undo',
                                    label: 'Undo',
                                    runUrl: '/admin/undo/u1',
                                } as never,
                            ],
                        },
                    },
                },
            ],
        };
        render(
            <Message
                message={message}
                conversation="c1"
                conversationsUrl="/admin/assistant/conversations"
                onAnswer={() => {}}
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: /Approved 2 comments/ }));
        expect(screen.getByRole('link', { name: 'Great read' }).getAttribute('href')).toBe('/admin/comments/4/edit');
        // The links stack, so each takes a whole line of a target's height.
        expect(screen.getByRole('link', { name: 'Great read' }).classList).toContain('min-h-(--hit)');
        expect(screen.getByText('Thanks').tagName).toBe('LI');
        const undo = screen.getByRole('button', { name: 'Undo' });
        undo.focus();
        fireEvent.click(undo);
        expect(post).toHaveBeenCalledWith('/admin/undo/u1', {}, expect.anything());
        expect(screen.queryByRole('button', { name: 'Undo' })).toBeNull();
        expect(document.activeElement, 'the step takes the focus that Undo had').toBe(
            screen.getByRole('button', { name: /Approved 2 comments/ }),
        );
        expect(
            screen.getByRole('button', { name: 'Approved 2 comments' }),
            'nothing says so before the server',
        ).toBeTruthy();
        // The server rolled the undo back and kept it.
        act(() => post.mock.calls[0][2]!.onHttpException!({ headers: { 'halogen-undo': 'kept' } } as never));
        expect(screen.getByRole('button', { name: 'Undo' })).toBeTruthy();
        post.mockRestore();
    });

    const undoable = (output: Partial<ToolSummary>): ConversationMessage => ({
        id: 'm2',
        role: 'assistant',
        metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
        parts: [
            {
                type: 'dynamic-tool',
                toolCallId: 't2',
                toolName: 'run-action',
                input: {},
                state: 'output-available',
                output: {
                    summary: 'Ran Approve',
                    notification: {
                        status: 'success',
                        title: 'Approved',
                        actions: [
                            { name: 'open', label: 'Open the list', url: '/admin/comments' },
                            { name: 'unapprove', label: 'Unapprove', runUrl: '/admin/comments/1/actions/unapprove' },
                        ] as never,
                    },
                    undo: { action: 'unapprove', expiresAt: '2026-12-17T08:10:00Z' },
                    ...output,
                },
            },
        ],
    });
    const drawn = (message: ConversationMessage) => (
        <Message message={message} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />
    );

    it('says that its run was undone and announces it once, but not for a run that was undone before', () => {
        vi.useFakeTimers({ now: new Date('2026-12-17T08:01:00Z') });
        const undone = undoable({ undone: { restored: 3, kept: 2, refused: 0 } });
        const { rerender, container } = render(drawn(undoable({})));
        expect(screen.getByRole('button', { name: 'Unapprove' })).toBeTruthy();
        rerender(drawn(undone));
        expect(screen.getByRole('button', { name: 'Ran Approve, 3 of 5 undone' })).toBeTruthy();
        expect(container.querySelector('.lucide-undo-2')).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'Unapprove' })).toBeNull();
        expect(screen.getByRole('link', { name: 'Open the list' }), "the toast's other action stays").toBeTruthy();
        rerender(drawn(undone));
        expect(announce.mock.calls).toEqual([['Ran Approve, 3 of 5 undone']]);
        cleanup();
        announce.mockClear();
        render(drawn(undoable({ undone: { restored: 0, kept: 1, refused: 0 } })));
        const line = screen.getByRole('button', { name: 'Ran Approve, nothing undone' });
        expect(line.querySelector('.lucide-check')).toBeTruthy();
        expect(announce).not.toHaveBeenCalled();
        vi.useRealTimers();
    });

    it('stops offering its Undo on an open page as its time passes', () => {
        vi.useFakeTimers({ now: new Date('2026-12-17T08:09:00Z') });
        render(drawn(undoable({})));
        expect(screen.getByRole('button', { name: 'Unapprove' })).toBeTruthy();
        act(() => vi.advanceTimersByTime(60_000));
        expect(screen.queryByRole('button', { name: 'Unapprove' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Ran Approve' })).toBeTruthy();
        vi.useRealTimers();
    });
});

function withAssistant(suggestions = ['What waits for a review?']) {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        component: 'Halogen/Resources/Index',
        props: {
            panel: {
                path: '/admin',
                locale: 'en',
                catalogUrl: english,
                assistant: { conversationsUrl: '/admin/assistant/conversations', suggestions },
            },
            auth: { user: { id: 1 } },
        },
    } as unknown as ReturnType<typeof usePage>);
}

describe('the assistant', () => {
    it("opens from the top bar's message icon", () => {
        withAssistant();
        render(<AssistantButton />);
        const icon = screen.getByRole('button', { name: 'Open the assistant' }).querySelector('svg');
        expect(icon?.classList.contains('lucide-message-square-text')).toBe(true);
    });

    it('offers its suggestions as rows, each led by an arrow, that ask their question', () => {
        withAssistant(['What waits for a review?', 'Publish the ready ones']);
        const fetch = vi.spyOn(globalThis, 'fetch').mockReturnValue(new Promise(() => {}));
        render(<Assistant tools={() => null} />);
        const rows = within(screen.getByRole('list', { name: 'Questions to start with' })).getAllByRole('button');
        expect(rows.map((row) => row.textContent)).toEqual(['What waits for a review?', 'Publish the ready ones']);
        expect(rows[0].firstElementChild?.getAttribute('aria-hidden')).toBe('true');
        rows[1].focus();
        fireEvent.click(rows[1]);
        expect(document.activeElement, 'the composer takes the focus from the question that left').toBe(
            screen.getByRole('textbox', { name: 'Message' }),
        );
        expect(fetch).toHaveBeenCalledWith(
            '/admin/assistant/conversations',
            expect.objectContaining({ method: 'POST', body: JSON.stringify({ text: 'Publish the ready ones' }) }),
        );
        expect(screen.queryByRole('list', { name: 'Questions to start with' })).toBeNull();
        expect(screen.getByText('Publish the ready ones')).toBeTruthy();
        fetch.mockRestore();
    });

    it("holds the answer's place while the run works, until its text comes", async () => {
        withAssistant();
        let write: (chunk: object) => void = () => {};
        let end = () => {};
        const body = new ReadableStream<Uint8Array>({
            start: (controller) => {
                write = (chunk) => controller.enqueue(new TextEncoder().encode(`data: ${JSON.stringify(chunk)}\n\n`));
                end = () => controller.close();
            },
        });
        const fetch = vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(body, { status: 200 }));
        render(<Assistant tools={() => null} />);
        const box = screen.getByRole('textbox', { name: 'Message' });
        fireEvent.change(box, { target: { value: 'Which posts wait?' } });
        fireEvent.keyDown(box, { key: 'Enter' });
        const [mine, pending] = within(screen.getByRole('list')).getAllByRole('listitem');
        expect(mine.textContent).toContain('Which posts wait?');
        expect(pending.textContent).toBe('Working…');
        expect(document.querySelector('[data-halogen-assistant] [role="status"]')?.textContent).toBe('');

        const metadata = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'running' };
        await act(async () => {
            write({ type: 'start', messageId: 'm2', messageMetadata: metadata });
            write({ type: 'start-step' });
            await new Promise((resolve) => setTimeout(resolve, 10));
        });
        expect(screen.getByText('Working…')).toBeTruthy();
        await act(async () => {
            write({ type: 'text-start', id: 'x1' });
            write({ type: 'text-delta', id: 'x1', delta: 'Two posts wait.' });
            await new Promise((resolve) => setTimeout(resolve, 10));
        });
        expect(screen.getByText('Two posts wait.')).toBeTruthy();
        expect(screen.queryByText('Working…')).toBeNull();

        // The run is announced as it starts, and its answer once, as it ends, never each word.
        await act(async () => {
            write({ type: 'text-delta', id: 'x1', delta: ' Both are **ready**.' });
            write({ type: 'text-end', id: 'x1' });
            write({ type: 'finish-step' });
            write({ type: 'finish', messageMetadata: { ...metadata, status: 'completed' } });
            end();
            await new Promise((resolve) => setTimeout(resolve, 10));
        });
        expect(announce.mock.calls).toEqual([
            ['Working…'],
            ['The assistant answered: Two posts wait. Both are ready.'],
        ]);
        fetch.mockRestore();
        localStorage.clear();
    });

    it('opens the kept conversation again, without the suggestions of an empty one while it loads', async () => {
        withAssistant();
        localStorage.setItem(userStorageKey('assistant', { auth: { user: { id: 1 } } } as never, '/admin'), 'c1');
        let respond: (data: object) => void = () => {};
        const request = vi.fn(
            () => new Promise((resolve) => (respond = (data) => resolve({ data: JSON.stringify(data) }))),
        );
        const client = vi.spyOn(http, 'getClient').mockReturnValue({ request } as never);
        render(<Assistant tools={(content) => content} />);
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/assistant/conversations/c1' }));
        expect(screen.queryByRole('list', { name: 'Questions to start with' })).toBeNull();

        const created = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z' };
        await act(async () =>
            respond({
                conversation: { id: 'c1', title: 'Which posts wait?', lastMessageAt: created.createdAt },
                messages: [
                    { id: 'm1', role: 'user', metadata: created, parts: [{ type: 'text', text: 'Which posts wait?' }] },
                    {
                        id: 'm2',
                        role: 'assistant',
                        metadata: { ...created, status: 'completed' },
                        parts: [{ type: 'text', text: 'Two posts wait.', state: 'done' }],
                    },
                ],
            }),
        );
        expect(screen.getByText('Which posts wait?')).toBeTruthy();
        expect(screen.getByText('Two posts wait.')).toBeTruthy();
        expect(screen.queryByRole('list', { name: 'Questions to start with' })).toBeNull();
        expect(announce, 'an answer that the user saw before is not read again').not.toHaveBeenCalled();

        const restart = screen.getByRole('button', { name: 'New conversation' });
        restart.focus();
        fireEvent.click(restart);
        expect(screen.getByRole('list', { name: 'Questions to start with' })).toBeTruthy();
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
        client.mockRestore();
        localStorage.clear();
    });

    it('follows its end as a part grows, stops when the user scrolls up, and brings what the user sends into view', async () => {
        withAssistant();
        localStorage.setItem(userStorageKey('assistant', { auth: { user: { id: 1 } } } as never, '/admin'), 'c1');
        const resized: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(callback: () => void) {
                    resized.push(callback);
                }
                observe() {}
                disconnect() {}
            },
        );
        let respond: (data: object) => void = () => {};
        const request = vi.fn(
            () => new Promise((resolve) => (respond = (data) => resolve({ data: JSON.stringify(data) }))),
        );
        const client = vi.spyOn(http, 'getClient').mockReturnValue({ request } as never);
        const fetch = vi.spyOn(globalThis, 'fetch').mockReturnValue(new Promise(() => {}));
        render(<Assistant tools={() => null} />);
        const created = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z' };
        await act(async () =>
            respond({
                conversation: { id: 'c1', title: 'How did publishing go?', lastMessageAt: created.createdAt },
                messages: [
                    { id: 'm1', role: 'user', metadata: created, parts: [{ type: 'text', text: 'How did it go?' }] },
                    {
                        id: 'm2',
                        role: 'assistant',
                        metadata: { ...created, status: 'completed' },
                        parts: [{ type: 'text', text: 'Twelve posts went out.', state: 'done' }],
                    },
                ],
            }),
        );
        const scroller = screen.getByText('Twelve posts went out.').closest<HTMLElement>('.overflow-y-auto')!;
        let height = 1000;
        Object.defineProperty(scroller, 'scrollHeight', { get: () => height });
        Object.defineProperty(scroller, 'clientHeight', { get: () => 400 });
        const grow = (to: number) => {
            height = to;
            act(() => resized.forEach((callback) => callback()));
        };

        grow(1600);
        expect(scroller.scrollTop).toBe(1600);
        scroller.scrollTop = 300;
        fireEvent.scroll(scroller);
        grow(2000);
        expect(scroller.scrollTop).toBe(300);

        const box = screen.getByRole('textbox', { name: 'Message' });
        fireEvent.change(box, { target: { value: 'And last quarter?' } });
        fireEvent.keyDown(box, { key: 'Enter' });
        expect(screen.getByText('And last quarter?')).toBeTruthy();
        expect(scroller.scrollTop).toBe(2000);
        client.mockRestore();
        fetch.mockRestore();
        vi.unstubAllGlobals();
        localStorage.clear();
    });
});

describe("the assistant's place", () => {
    it('opens from its shortcut, gives its composer the focus from the page, and closes from inside', async () => {
        withAssistant();
        window.innerWidth = 1440;
        render(
            <SidebarProvider>
                <SidePanelProvider>
                    <SidePanelDock>
                        <button type="button">On the page</button>
                        <AssistantButton />
                    </SidePanelDock>
                    <AssistantOwner />
                </SidePanelProvider>
            </SidebarProvider>,
        );
        const onPage = screen.getByRole('button', { name: 'On the page' });
        onPage.focus();
        act(reachAssistant);
        await screen.findByRole('region', { name: 'Assistant' });
        expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Assistant' }));

        // Pressed again before the assistant's code has come, the composer takes the focus as it shows.
        onPage.focus();
        act(reachAssistant);
        expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull();
        await act(() => vi.dynamicImportSettled());
        expect(document.activeElement, 'the shortcut brings the focus back').toBe(
            screen.getByRole('textbox', { name: 'Message' }),
        );
        onPage.focus();
        act(reachAssistant);
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
        act(reachAssistant);
        expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
        expect(document.activeElement).toBe(onPage);

        // The top bar's button opens and closes it, wherever the focus is.
        const button = screen.getByRole('button', { name: 'Open the assistant' });
        fireEvent.click(button);
        await screen.findByRole('region', { name: 'Assistant' });
        expect(button.getAttribute('aria-expanded')).toBe('true');
        fireEvent.click(button);
        expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
        window.innerWidth = 1024;
    });
});

describe('an answered proposal', () => {
    const answered = (approved: boolean): ConversationMessage => ({
        id: 'm3',
        role: 'assistant',
        metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
        parts: [
            {
                type: 'dynamic-tool',
                toolCallId: 't3',
                toolName: 'run-action',
                input: { resource: 'comments', action: 'approve-selected' },
                state: approved ? 'output-available' : 'output-denied',
                ...(approved && { output: { summary: 'Ran Approve' } }),
                approval: {
                    id: 'a6',
                    approved,
                    descriptor: {
                        label: 'Approve',
                        summary: 'Approve 10 comments',
                        expiresAt: '2026-12-17T09:00:00Z',
                        records: [{ title: 'Comment by Thu Ha Nguyen', description: 'Great read.' }],
                        count: 10,
                        undoable: true,
                    },
                },
            },
        ],
    });

    it('stays as a line of what the user approved, which opens to the records that it named', () => {
        render(<Message message={answered(true)} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />);
        expect(screen.queryByRole('region', { name: 'Waiting for your answer' })).toBeNull();
        expect(screen.queryByText('Comment by Thu Ha Nguyen')).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'You approved: Approve 10 comments' }));
        const items = screen.getAllByRole('listitem').map((item) => item.textContent);
        expect(items).toEqual(['Comment by Thu Ha NguyenGreat read.', 'and 9 more records']);
        expect(screen.getByRole('button', { name: /Ran Approve/ })).toBeTruthy();
    });

    it('says what the user declined', () => {
        render(<Message message={answered(false)} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />);
        expect(screen.getByRole('button', { name: 'You declined: Approve 10 comments' })).toBeTruthy();
    });

    it('leads with an icon, as the steps do, and turns its chevron down while it is open', () => {
        render(<Message message={answered(true)} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />);
        const line = screen.getByRole('button', { name: 'You approved: Approve 10 comments' });
        expect(line.firstElementChild?.classList.contains('lucide-user-round-check')).toBe(true);
        const chevron = line.querySelector('.lucide-chevron-right')!;
        expect(chevron.classList).toContain('group-data-open/step:rotate-90');
        expect(line.classList).toContain('group/step');
        fireEvent.click(line);
        expect(line.hasAttribute('data-open')).toBe(true);
    });
});

describe('a failed step', () => {
    it('keeps its error out of its name, and describes it with the error', () => {
        render(<Message message={answer('failed')} conversation="c1" conversationsUrl="/c" onAnswer={() => {}} />);
        expect(
            screen.getByRole('button', { name: 'list-records', description: 'Posts are closed to you.' }),
        ).toBeTruthy();
    });
});

const answer = (status: 'completed' | 'failed'): ConversationMessage => ({
    id: 'm1',
    role: 'assistant',
    metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status },
    parts: [
        {
            type: 'dynamic-tool',
            toolCallId: 't1',
            toolName: 'list-records',
            input: {},
            state: status === 'failed' ? 'output-error' : 'output-available',
            ...(status === 'failed'
                ? { errorText: 'Posts are closed to you.' }
                : { output: { summary: 'Listed 2 posts' } }),
        },
        { type: 'text', text: 'Two posts **wait**.', state: 'done' },
    ],
});

const noop = () => {};

describe('each state of the assistant', () => {
    it.each<[string, () => ReactNode]>([
        ['empty', () => <Composer status={undefined} reading={false} onSend={noop} onStop={noop} onRetry={noop} />],
        ['working', () => <Composer status="running" reading onSend={noop} onStop={noop} onRetry={noop} />],
        [
            'waiting for an answer',
            () => (
                <>
                    <ProposalCard
                        calls={[proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')]}
                        onAnswer={noop}
                    />
                    <Composer status="awaitingApproval" reading={false} onSend={noop} onStop={noop} onRetry={noop} />
                </>
            ),
        ],
        [
            'answered',
            () => <Message message={answer('completed')} conversation="c1" conversationsUrl="/c" onAnswer={noop} />,
        ],
        [
            'failed',
            () => (
                <>
                    <Message message={answer('failed')} conversation="c1" conversationsUrl="/c" onAnswer={noop} />
                    <Composer status="failed" reading={false} onSend={noop} onStop={noop} onRetry={noop} />
                </>
            ),
        ],
        [
            'over the limit',
            () => (
                <Composer
                    status={undefined}
                    reading={false}
                    failure={{ message: 'You have sent 10 messages in a minute.', retryAfter: 42 }}
                    onSend={noop}
                    onStop={noop}
                    onRetry={noop}
                />
            ),
        ],
    ])('passes axe %s', async (_, ui) => {
        render(<section aria-label="Assistant">{ui()}</section>);
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });
});
