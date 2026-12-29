// @vitest-environment jsdom
import {
    userStorageKey,
    type ConversationMessage,
    type MessageStatus,
    type ToolMessagePart,
    type ToolSummary,
} from '@halogenhq/core';
import { offerContext } from '@halogenhq/core/assistant-context';
import { http, router } from '@inertiajs/svelte';
import { createEvent, fireEvent, screen, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { box, cleanup, render, showPage } from '@/test/draw.svelte';
import { pathOf, textOf } from '@/test/events';
import { type Drawn, component, part } from '@/test/parts';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Assistant from '@/components/assistant/assistant.svelte';
import { AssistantButton, AssistantOwner, reachAssistant } from '@/components/assistant/assistant-button';
import Composer from '@/components/assistant/composer.svelte';
import Message from '@/components/assistant/message.svelte';
import { ProposalCard } from '@/components/assistant/proposal-card';
import StateLine from '@/components/assistant/state-line.svelte';
import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { page } from '@/test/page.svelte';

const announce = vi.hoisted(() => vi.fn());

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce,
}));

beforeEach(() => showList());

afterEach(() => {
    cleanup();
    announce.mockClear();
});

// A list's page, which offers itself to a message.
function showList(panel: object = {}) {
    showPage('/admin/posts', { panel: { path: '/admin', ...panel }, auth: { user: { id: 1 } } });
    page.component = 'Halogen/Resources/Index';
}

async function composer(props: { status?: MessageStatus; reading?: boolean } = {}) {
    const handlers = { onSend: vi.fn(), onStop: vi.fn() };
    await render(() => part(Composer, { status: undefined, reading: false, ...handlers, ...props }));
    return { ...handlers, box: screen.getByRole('textbox', { name: 'Message' }) };
}

describe('the composer', () => {
    it('sends with Enter, but breaks the line with Shift and waits while an input method composes', async () => {
        const { onSend, box } = await composer();
        await fireEvent.input(box, { target: { value: 'What waits for review?' } });
        await fireEvent.keyDown(box, { key: 'Enter', shiftKey: true });
        await fireEvent.keyDown(box, { key: 'Enter', isComposing: true });
        expect(onSend).not.toHaveBeenCalled();
        await fireEvent.keyDown(box, { key: 'Enter' });
        expect(onSend).toHaveBeenCalledExactlyOnceWith('What waits for review?', []);
        expect((box as HTMLTextAreaElement).value).toBe('');
    });

    it("labels a phone's return key Send, since it sends", async () => {
        const { box } = await composer();
        expect(box.getAttribute('enterkeyhint')).toBe('send');
    });

    it("shares the page's own reference until the user takes it off, and a selection once the user turns it on", async () => {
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
        const { onSend, box } = await composer();
        const chips = screen.getByRole('group', { name: 'Shared with the message' });
        expect(chips.querySelectorAll('[aria-pressed="true"]')).toHaveLength(1);
        await fireEvent.click(screen.getByRole('button', { name: '2 posts' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Posts' }));
        await fireEvent.input(box, { target: { value: 'Publish them' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        expect(onSend.mock.lastCall![1]).toEqual([
            { type: 'selection', resource: 'posts', selection: { keys: ['1', '2'] } },
        ]);
        withdraw.forEach((stop) => stop());
    });

    it('marks a shared chip with a check, which tells it apart by more than its fill', async () => {
        const withdraw = offerContext({
            type: 'list',
            label: 'Posts',
            read: () => ({ type: 'list', resource: 'posts', query: '' }),
        });
        await composer();
        const chip = screen.getByRole('button', { name: 'Posts' });
        expect(chip.querySelector('.lucide-check')?.getAttribute('aria-hidden')).toBe('true');
        await fireEvent.click(chip);
        expect(chip.querySelector('.lucide-check')).toBeNull();
        withdraw();
    });

    it('keeps a form off for the next form that a visit shows, though the first was on', async () => {
        const form = (key: string) => ({
            type: 'form' as const,
            resource: 'posts',
            key,
            label: 'This form',
            read: () => ({ type: 'form' as const, resource: 'posts', key, values: { title: key } }),
        });
        const withdraw = offerContext(form('12'));
        const { onSend, box } = await composer();
        await fireEvent.click(screen.getByRole('button', { name: 'This form' }));
        expect(screen.getByRole('button', { name: 'This form' }).getAttribute('aria-pressed')).toBe('true');
        withdraw();
        const next = offerContext(form('14'));
        await tick();
        expect(screen.getByRole('button', { name: 'This form' }).getAttribute('aria-pressed')).toBe('false');
        await fireEvent.input(box, { target: { value: 'Tighten the excerpt' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Send' }));
        expect(onSend.mock.lastCall![1]).toEqual([]);
        next();
    });

    it('keeps its state line in the accessibility tree while it is empty, so that a state that comes is read', async () => {
        await render(() => part(StateLine, { status: undefined, working: false, onRetry: () => {} }));
        const line = screen.getByRole('status');
        expect(textOf(line)).toBe('');
        expect(line.classList).not.toContain('empty:hidden');
    });

    it('keeps the focus on its button as Stop turns into Send at the end of the answer', async () => {
        const handlers = { onSend: vi.fn(), onStop: vi.fn() };
        const { rerender } = await render(() => part(Composer, { status: 'running', reading: true, ...handlers }));
        const stop = screen.getByRole('button', { name: 'Stop' });
        stop.focus();
        await rerender(() => part(Composer, { status: 'stopped', reading: false, ...handlers }));
        const send = screen.getByRole('button', { name: 'Send' });
        expect(document.activeElement).toBe(send);
        expect(send.getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(send);
        expect(handlers.onSend).not.toHaveBeenCalled();
    });

    it('offers Stop while the answer comes, and says when a refused message may go again', async () => {
        const working = await composer({ reading: true, status: 'running' });
        await fireEvent.click(screen.getByRole('button', { name: 'Stop' }));
        expect(working.onStop).toHaveBeenCalledOnce();
        cleanup();

        const line = { working: false, onRetry: vi.fn() };
        const { rerender } = await render(() => part(StateLine, { ...line, status: 'running', working: true }));
        expect(textOf(screen.getByRole('status'))).toBe('');
        const failure = { message: 'You have sent 10 messages in a minute.', retryAfter: 42 };
        await rerender(() => part(StateLine, { ...line, status: undefined, failure }));
        expect(textOf(screen.getByRole('status'))).toBe(
            'You have sent 10 messages in a minute. Try again in 42 seconds',
        );
        expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
        await rerender(() => part(StateLine, { ...line, status: 'failed' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(line.onRetry).toHaveBeenCalledOnce();
    });

    it('sends nothing past the length that the server takes, and says by how much', async () => {
        const { onSend, box } = await composer();
        await fireEvent.input(box, { target: { value: 'x'.repeat(10_002) } });
        expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true');
        expect(screen.getByRole('textbox', { name: 'Message', description: '2 characters too many' })).toBe(box);
        await fireEvent.keyDown(box, { key: 'Enter' });
        expect(onSend).not.toHaveBeenCalled();
    });

    it('gives the focus back to the page with Escape', async () => {
        const heading = document.createElement('h1');
        heading.id = 'halogen-content';
        heading.tabIndex = -1;
        document.body.append(heading);
        const { box } = await composer();
        box.focus();
        await fireEvent.keyDown(box, { key: 'Escape' });
        expect(document.activeElement).toBe(heading);
        heading.remove();
    });

    it('leaves Escape to the dialog that it lies in over the page, which closes', async () => {
        const handlers = { onSend: vi.fn(), onStop: vi.fn() };
        await render(() =>
            part('div', { role: 'dialog', 'aria-label': 'Assistant' }, [
                part(Composer, { status: undefined, reading: false, ...handlers }),
            ]),
        );
        const box = screen.getByRole('textbox', { name: 'Message' });
        box.focus();
        const escape = createEvent.keyDown(box, { key: 'Escape' });
        await fireEvent(box, escape);
        expect(escape.defaultPrevented, 'the dialog hears Escape').toBe(false);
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
    it("shows the server's words, a field from its old value to the new one, and answers all at once", async () => {
        const onAnswer = vi.fn();
        await render(() =>
            part(ProposalCard, { calls: [proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')], onAnswer }),
        );
        const card = screen.getByRole('region', { name: 'Waiting for your answer' });
        expect(screen.getByText('Publish “Rust in production”')).toBeTruthy();
        // Each proposal's buttons share their names, so its line describes them.
        expect(screen.getByRole('button', { name: 'Approve', description: 'Publish “Go 1.27”' })).toBeTruthy();
        expect(
            screen.getByRole('button', { name: 'Decline', description: 'Publish “Rust in production”' }),
        ).toBeTruthy();
        expect(textOf(card)).toContain('ready → published');
        await fireEvent.click(screen.getByRole('button', { name: 'Approve all' }));
        expect(onAnswer).toHaveBeenCalledExactlyOnceWith([
            { id: 'a1', approved: true },
            { id: 'a2', approved: true },
        ]);
    });

    it("keeps each proposal's answer until the last one, and sends them together, as the step goes on once all are answered", async () => {
        const onAnswer = vi.fn();
        await render(() =>
            part(ProposalCard, { calls: [proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')], onAnswer }),
        );
        const [, second] = screen.getAllByRole('button', { name: 'Decline' });
        await fireEvent.click(second);
        expect(onAnswer).not.toHaveBeenCalled();
        expect(second.getAttribute('aria-pressed')).toBe('true');
        await fireEvent.click(screen.getAllByRole('button', { name: 'Approve' })[0]);
        expect(onAnswer).toHaveBeenCalledExactlyOnceWith([
            { id: 'a1', approved: true },
            { id: 'a2', approved: false },
        ]);
    });

    it("shows what an action runs with under its fields' labels, and the value that a secret field takes", async () => {
        const call = proposal('a3', 'Rust in production');
        call.approval!.descriptor = {
            ...call.approval!.descriptor!,
            changes: [{ field: 'api_token', label: 'API token', old: null, new: 'tok_51', masked: true }],
            input: [{ field: 'published_at', label: 'Publish at', value: '2027-01-05T02:00:00Z' }],
        };
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        const card = screen.getByRole('region', { name: 'Waiting for your answer' });
        expect(textOf(card)).toContain('Publish at 2027-01-05T02:00:00Z');
        expect(textOf(card)).toContain('tok_51, replaces a hidden value');
    });

    it('writes an amount of money, a date and a time as the form does', async () => {
        const call = proposal('a5', 'Rust in production');
        const money = { component: 'TextInput', required: false, currency: 'USD', minorUnits: true } as const;
        const picker = { component: 'DateTimePicker', required: false, inputWidth: '10rem' } as const;
        const [day, moment] = [
            { ...picker, name: 'publish_on', label: 'Publish on', withoutTime: true },
            { ...picker, name: 'call_at', label: 'Call at', timezone: 'Asia/Ho_Chi_Minh' },
        ];
        const [fee, bonus] = [
            { ...money, name: 'fee', label: 'Fee' },
            { ...money, name: 'bonus', label: 'Bonus' },
        ];
        call.approval!.descriptor = {
            ...call.approval!.descriptor!,
            changes: [
                { field: 'fee', label: 'Fee', old: 1999, new: 2500, component: fee },
                { field: 'publish_on', label: 'Publish on', old: null, new: '2026-03-04', component: day },
                {
                    field: 'call_at',
                    label: 'Call at',
                    old: '2026-03-04T18:30:00Z',
                    new: '2026-03-04T19:00:00Z',
                    component: moment,
                },
            ],
            input: [{ field: 'bonus', label: 'Bonus', value: 700, component: bonus }],
        };
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        const card = screen.getByRole('region', { name: 'Waiting for your answer' });
        expect(textOf(card)).toContain('$19.99 → $25.00');
        expect(textOf(card)).toContain('Bonus $7.00');
        expect(textOf(card)).toContain('→ Mar 4, 2026');
        expect(textOf(card)).toMatch(/Mar 5, 2026, 1:30\sAM → Mar 5, 2026, 2:00\sAM/);
    });

    it('counts the records that its approval writes beyond those it names', async () => {
        const call = proposal('a4', 'First pending comment');
        call.approval!.descriptor = { ...call.approval!.descriptor!, count: 40 };
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        const items = screen.getAllByRole('listitem').map((item) => textOf(item));
        expect(items).toEqual(['First pending comment', 'and 39 more records']);
        // A save says nothing of an undo, which another save gives.
        expect(screen.queryByText('You can undo this')).toBeNull();
        expect(screen.queryByText("This can't be undone")).toBeNull();
    });

    it('names its one record in its summary alone, under which it keeps the line that tells it apart', async () => {
        await render(() => part(ProposalCard, { calls: [proposal('a6', 'Rust in production')], onAnswer: vi.fn() }));
        expect(screen.queryByRole('list')).toBeNull();
        expect(screen.getAllByText(/Rust in production/)).toHaveLength(1);
        cleanup();

        const call = proposal('a7', 'Comment by Thu Ha Nguyen');
        call.approval!.descriptor!.records = [{ title: 'Comment by Thu Ha Nguyen', description: 'Great read.' }];
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        expect(screen.queryByRole('list')).toBeNull();
        expect(screen.getByText('Great read.')).toBeTruthy();
    });

    it("opens a record by a visit, which keeps the panel's state", async () => {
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
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        await fireEvent.click(screen.getByRole('link', { name: 'Go 1.27' }));
        expect(new URL(String(visit.mock.calls[0][0]), location.href).pathname).toBe('/admin/posts/2');
        visit.mockRestore();
    });

    it('names five records with the line that tells each apart, counts the rest, and says whether it can be undone', async () => {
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
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        const items = screen.getAllByRole('listitem').map((item) => textOf(item));
        expect(items).toHaveLength(6);
        expect(items[0]).toBe('Comment by Thu Ha Nguyen 1 Line 1 of the comment');
        expect(items[5]).toBe('and 7 more records');
        expect(screen.getByText('You can undo this')).toBeTruthy();
        cleanup();

        call.approval!.descriptor = { ...call.approval!.descriptor, undoable: false };
        await render(() => part(ProposalCard, { calls: [call], onAnswer: vi.fn() }));
        expect(screen.getByText("This can't be undone")).toBeTruthy();
    });
});

describe('a message', () => {
    it("gives the focus to the line that takes the card's place once the user answers it", async () => {
        const waiting: ConversationMessage = {
            id: 'm4',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'awaitingApproval' },
            parts: [proposal('a1', 'Rust in production')],
        };
        const Answering = component(() => {
            const message = box(waiting);
            const answer = ([{ approved }]: { approved: boolean }[]) => {
                message.current = {
                    ...waiting,
                    metadata: { ...waiting.metadata, status: 'running' },
                    parts: waiting.parts.map((part) =>
                        part.type === 'dynamic-tool'
                            ? { ...part, state: 'approval-responded', approval: { ...part.approval!, approved } }
                            : part,
                    ),
                };
            };
            return () =>
                part(Message, {
                    message: message.current,
                    conversation: 'c1',
                    conversationsUrl: '/c',
                    onAnswer: answer,
                });
        });
        await render(() => part(Answering));
        const decline = screen.getByRole('button', { name: 'Decline' });
        decline.focus();
        await fireEvent.click(decline);
        expect(screen.queryByRole('region', { name: 'Waiting for your answer' })).toBeNull();
        expect(textOf(document.activeElement)).toBe('You declined: Publish “Rust in production”');
    });

    it("draws the assistant's Markdown with links within the panel alone, and a line for each call", async () => {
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
        await render(() =>
            part(Message, {
                message,
                conversation: 'c1',
                conversationsUrl: '/admin/assistant/conversations',
                onAnswer: () => {},
            }),
        );
        expect(screen.getByRole('heading', { name: 'Assistant' })).toBeTruthy();
        expect(screen.getByRole('button', { name: /Listed 2 posts/ })).toBeTruthy();
        expect(pathOf(screen.getByRole('link', { name: 'one' }))).toBe('/admin/posts/1');
        expect(screen.queryByRole('link', { name: 'another' })).toBeNull();
        expect(screen.getByText('Two').tagName).toBe('STRONG');
    });

    it('says that the model returned no answer, where a completed answer holds no text and no call', async () => {
        const message: ConversationMessage = {
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'completed' },
            parts: [{ type: 'text', text: ' ', state: 'done' }],
        };
        await render(() =>
            part(Message, {
                message,
                conversation: 'c1',
                conversationsUrl: '/admin/assistant/conversations',
                onAnswer: () => {},
            }),
        );
        expect(screen.getByText('No answer came back. Try again.')).toBeTruthy();
    });

    it('keeps the steps that follow each other in one run, which a text ends', async () => {
        const [step, text] = answer('completed').parts;
        const again = { ...(step as ToolMessagePart), toolCallId: 't2' };
        const later = { ...(step as ToolMessagePart), toolCallId: 't3' };
        const { container } = await render(() =>
            part(Message, {
                message: { ...answer('completed'), parts: [step, { type: 'step-start' }, again, text, later] },
                conversation: 'c1',
                conversationsUrl: '/c',
                onAnswer: () => {},
            }),
        );
        const runs = [...container.querySelectorAll('[data-slot="trace"]')];
        expect(runs.map((run) => run.querySelectorAll('button').length)).toEqual([2, 1]);
    });

    it('shows a call at work while its run goes on, and no longer once the run stopped', async () => {
        const call = { ...(answer('completed').parts[0] as ToolMessagePart), output: undefined, title: 'List posts' };
        const message = (status: 'running' | 'interrupted'): ConversationMessage => ({
            ...answer('completed'),
            metadata: { ...answer('completed').metadata, status },
            parts: [{ ...call, state: 'input-available' }],
        });
        const drawn = (shown: ConversationMessage) =>
            part(Message, { message: shown, conversation: 'c1', conversationsUrl: '/c', onAnswer: () => {} });
        const { rerender, container } = await render(() => drawn(message('running')));
        expect(screen.getByText('List posts')).toBeTruthy();
        expect(container.querySelector('[data-status="running"]')).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
        await rerender(() => drawn(message('interrupted')));
        expect(container.querySelector('[data-status="running"]')).toBeNull();
        expect(screen.getByRole('button', { name: 'List posts' })).toBeTruthy();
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
        await render(() =>
            part(Message, {
                message,
                conversation: undefined,
                conversationsUrl: '/admin/assistant/conversations',
                onAnswer: () => {},
            }),
        );
        await fireEvent.click(screen.getByRole('button', { name: /Listed 2 posts/ }));
        const terms = await screen.findAllByRole('term');
        expect(terms.map((term) => [textOf(term), textOf(term.nextElementSibling)])).toEqual([
            ['resource', 'posts'],
            ['filters.stage', 'review'],
            ['columns', 'title, stage'],
            ['search', 'Empty'],
        ]);
        const json = screen.getByLabelText('Details');
        expect(terms[0].compareDocumentPosition(json) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(JSON.parse(json.textContent!)).toEqual(input);
    });

    it("says that a call showed a screen, whose own title heads the screen's card", async () => {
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
        await render(() =>
            part(Message, {
                message,
                conversation: undefined,
                conversationsUrl: '/admin/assistant/conversations',
                onAnswer: () => {},
            }),
        );
        expect(screen.getByRole('button', { name: /Showed a screen/ })).toBeTruthy();
        expect(screen.queryByText('Review desk')).toBeNull();
    });

    it('shows the text as it comes, and as Markdown once it ends or its reading stops', async () => {
        const message = (state: 'streaming' | 'done'): ConversationMessage => ({
            id: 'm1',
            role: 'assistant',
            metadata: { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'running' },
            parts: [{ type: 'text', text: '**Two** wait', state }],
        });
        const drawn = async (shown: ConversationMessage, reading: boolean) => {
            const { container } = await render(() =>
                part(Message, {
                    message: shown,
                    reading,
                    conversation: 'c1',
                    conversationsUrl: '/c',
                    onAnswer: () => {},
                }),
            );
            return container;
        };
        const streaming = await drawn(message('streaming'), true);
        expect(streaming.querySelector('strong')).toBeNull();
        expect(textOf(streaming.querySelector('p'))).toBe('**Two** wait');
        cleanup();
        expect(textOf((await drawn(message('done'), true)).querySelector('strong'))).toBe('Two');
        cleanup();
        expect(textOf((await drawn(message('streaming'), false)).querySelector('strong'))).toBe('Two');
    });

    it("offers the Undo of an action that ran in its step, once, and links the step's records", async () => {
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
        await render(() =>
            part(Message, {
                message,
                conversation: 'c1',
                conversationsUrl: '/admin/assistant/conversations',
                onAnswer: () => {},
            }),
        );
        await fireEvent.click(screen.getByRole('button', { name: /Approved 2 comments/ }));
        expect(pathOf(screen.getByRole('link', { name: 'Great read' }))).toBe('/admin/comments/4/edit');
        expect(screen.getByText('Thanks').tagName).toBe('LI');
        const undo = screen.getByRole('button', { name: 'Undo' });
        undo.focus();
        await fireEvent.click(undo);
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
        await post.mock.calls[0][2]!.onHttpException!({ headers: { 'halogen-undo': 'kept' } } as never);
        await tick();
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
    const drawn = (message: ConversationMessage) =>
        part(Message, { message, conversation: 'c1', conversationsUrl: '/c', onAnswer: () => {} });

    it('says that its run was undone and announces it once, but not for a run that was undone before', async () => {
        vi.useFakeTimers({ now: new Date('2026-12-17T08:01:00Z') });
        const undone = undoable({ undone: { restored: 3, kept: 2, refused: 0 } });
        const { rerender, container } = await render(() => drawn(undoable({})));
        expect(screen.getByRole('button', { name: 'Unapprove' })).toBeTruthy();
        await rerender(() => drawn(undone));
        expect(screen.getByRole('button', { name: 'Ran Approve, 3 of 5 undone' })).toBeTruthy();
        expect(container.querySelector('.lucide-undo-2')).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'Unapprove' })).toBeNull();
        expect(screen.getByRole('link', { name: 'Open the list' }), "the toast's other action stays").toBeTruthy();
        await rerender(() => drawn(undone));
        expect(announce.mock.calls).toEqual([['Ran Approve, 3 of 5 undone']]);
        cleanup();
        announce.mockClear();
        await render(() => drawn(undoable({ undone: { restored: 0, kept: 1, refused: 0 } })));
        const line = screen.getByRole('button', { name: 'Ran Approve, nothing undone' });
        expect(line.querySelector('.lucide-check')).toBeTruthy();
        expect(announce).not.toHaveBeenCalled();
        vi.useRealTimers();
    });

    it('stops offering its Undo on an open page as its time passes', async () => {
        vi.useFakeTimers({ now: new Date('2026-12-17T08:09:00Z') });
        await render(() => drawn(undoable({})));
        expect(screen.getByRole('button', { name: 'Unapprove' })).toBeTruthy();
        vi.advanceTimersByTime(60_000);
        await tick();
        expect(screen.queryByRole('button', { name: 'Unapprove' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Ran Approve' })).toBeTruthy();
        vi.useRealTimers();
    });
});

function withAssistant(suggestions = ['What waits for a review?']) {
    showList({ assistant: { conversationsUrl: '/admin/assistant/conversations', suggestions } });
}

describe('the assistant', () => {
    it("opens from the top bar's message icon", async () => {
        withAssistant();
        await render(() => part(AssistantButton));
        const icon = screen.getByRole('button', { name: 'Open the assistant' }).querySelector('svg');
        expect(icon?.classList.contains('lucide-message-square-text')).toBe(true);
    });

    it('offers its suggestions, which ask their question', async () => {
        withAssistant(['What waits for a review?', 'Publish the ready ones']);
        const fetch = vi.spyOn(globalThis, 'fetch').mockReturnValue(new Promise(() => {}));
        await render(() => part(Assistant, { onComposer: () => {} }));
        const rows = within(screen.getByRole('list', { name: 'Questions to start with' })).getAllByRole('button');
        expect(rows.map((row) => textOf(row))).toEqual(['What waits for a review?', 'Publish the ready ones']);
        rows[1].focus();
        await fireEvent.click(rows[1]);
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
        await render(() => part(Assistant, { onComposer: () => {} }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await fireEvent.input(box, { target: { value: 'Which posts wait?' } });
        await fireEvent.keyDown(box, { key: 'Enter' });
        const thread = screen.getByRole('log');
        expect(textOf(within(thread).getByRole('article'))).toContain('Which posts wait?');
        expect(within(thread).getByText('Working…')).toBeTruthy();
        // The answer is announced as a whole, so the log itself stays quiet.
        expect(thread.getAttribute('aria-live')).toBe('off');
        expect(textOf(document.querySelector('[data-halogen-assistant] [role="status"]'))).toBe('');

        const metadata = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'running' };
        write({ type: 'start', messageId: 'm2', messageMetadata: metadata });
        write({ type: 'start-step' });
        await new Promise((resolve) => setTimeout(resolve, 10));
        expect(screen.getByText('Working…')).toBeTruthy();
        write({ type: 'text-start', id: 'x1' });
        write({ type: 'text-delta', id: 'x1', delta: 'Two posts wait.' });
        await new Promise((resolve) => setTimeout(resolve, 10));
        expect(screen.getByText('Two posts wait.')).toBeTruthy();
        expect(screen.queryByText('Working…')).toBeNull();

        // The run is announced as it starts, and its answer once, as it ends, never each word.
        write({ type: 'text-delta', id: 'x1', delta: ' Both are **ready**.' });
        write({ type: 'text-end', id: 'x1' });
        write({ type: 'finish-step' });
        write({ type: 'finish', messageMetadata: { ...metadata, status: 'completed' } });
        end();
        await new Promise((resolve) => setTimeout(resolve, 10));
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
        const tools = document.body.appendChild(document.createElement('div'));
        await render(() => part(Assistant, { tools, onComposer: () => {} }));
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/assistant/conversations/c1' }));
        expect(screen.queryByRole('list', { name: 'Questions to start with' })).toBeNull();

        const created = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z' };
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
        });
        await screen.findByText('Two posts wait.');
        expect(screen.getByText('Which posts wait?')).toBeTruthy();
        expect(screen.getByText('Two posts wait.')).toBeTruthy();
        expect(screen.queryByRole('list', { name: 'Questions to start with' })).toBeNull();
        expect(announce, 'an answer that the user saw before is not read again').not.toHaveBeenCalled();

        const restart = screen.getByRole('button', { name: 'New conversation' });
        restart.focus();
        await fireEvent.click(restart);
        expect(screen.getByRole('list', { name: 'Questions to start with' })).toBeTruthy();
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
        client.mockRestore();
        tools.remove();
        localStorage.clear();
    });

    it('holds the thread in a named region that the keyboard scrolls', async () => {
        withAssistant();
        const fetch = vi.spyOn(globalThis, 'fetch').mockReturnValue(new Promise(() => {}));
        await render(() => part(Assistant, { onComposer: () => {} }));
        const box = screen.getByRole('textbox', { name: 'Message' });
        await fireEvent.input(box, { target: { value: 'And last quarter?' } });
        await fireEvent.keyDown(box, { key: 'Enter' });
        const region = screen.getByRole('region', { name: 'Conversation' });
        expect(region.tabIndex).toBe(0);
        expect(within(region).getByText('And last quarter?')).toBeTruthy();
        fetch.mockRestore();
    });
});

describe("the assistant's place", () => {
    it('opens from its shortcut, gives its composer the focus from the page, and closes from inside', async () => {
        withAssistant();
        window.innerWidth = 1440;
        await render(() =>
            part(SidebarProvider, null, () => [
                part(SidePanelProvider, null, () => [
                    part(SidePanelDock, null, () => [
                        part('button', { type: 'button' }, 'On the page'),
                        part(AssistantButton),
                    ]),
                    part(AssistantOwner),
                ]),
            ]),
        );
        const onPage = screen.getByRole('button', { name: 'On the page' });
        onPage.focus();
        reachAssistant();
        await tick();
        await screen.findByRole('region', { name: 'Assistant' });
        expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Assistant' }));

        // Pressed again before the assistant's code has come, the composer takes the focus as it shows.
        onPage.focus();
        reachAssistant();
        await tick();
        expect(screen.queryByRole('textbox', { name: 'Message' })).toBeNull();
        await vi.dynamicImportSettled();
        await tick();
        expect(document.activeElement, 'the shortcut brings the focus back').toBe(
            screen.getByRole('textbox', { name: 'Message' }),
        );
        onPage.focus();
        reachAssistant();
        await tick();
        expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Message' }));
        reachAssistant();
        await tick();
        expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
        expect(document.activeElement).toBe(onPage);

        // The top bar's button opens and closes it, wherever the focus is.
        const button = screen.getByRole('button', { name: 'Open the assistant' });
        await fireEvent.click(button);
        await screen.findByRole('region', { name: 'Assistant' });
        expect(button.getAttribute('aria-expanded')).toBe('true');
        await fireEvent.click(button);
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

    it('stays as a line of what the user approved, which opens to the records that it named', async () => {
        await render(() =>
            part(Message, { message: answered(true), conversation: 'c1', conversationsUrl: '/c', onAnswer: () => {} }),
        );
        expect(screen.queryByRole('region', { name: 'Waiting for your answer' })).toBeNull();
        expect(screen.queryByText('Comment by Thu Ha Nguyen')).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'You approved: Approve 10 comments' }));
        const items = screen.getAllByRole('listitem').map((item) => textOf(item));
        expect(items).toEqual(['Comment by Thu Ha Nguyen Great read.', 'and 9 more records']);
        expect(screen.getByRole('button', { name: /Ran Approve/ })).toBeTruthy();
    });

    it('says what the user declined', async () => {
        await render(() =>
            part(Message, { message: answered(false), conversation: 'c1', conversationsUrl: '/c', onAnswer: () => {} }),
        );
        expect(screen.getByRole('button', { name: 'You declined: Approve 10 comments' })).toBeTruthy();
    });
});

describe('a failed step', () => {
    it('keeps its error out of its name, and describes it with the error', async () => {
        await render(() =>
            part(Message, {
                message: answer('failed'),
                conversation: 'c1',
                conversationsUrl: '/c',
                onAnswer: () => {},
            }),
        );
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
    it.each<[string, () => Drawn]>([
        ['empty', () => part(Composer, { status: undefined, reading: false, onSend: noop, onStop: noop })],
        ['working', () => part(Composer, { status: 'running', reading: true, onSend: noop, onStop: noop })],
        [
            'waiting for an answer',
            () => [
                part(ProposalCard, {
                    calls: [proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')],
                    onAnswer: noop,
                }),
                part(StateLine, { status: 'awaitingApproval', working: false, onRetry: noop }),
                part(Composer, { status: 'awaitingApproval', reading: false, onSend: noop, onStop: noop }),
            ],
        ],
        [
            'answered',
            () =>
                part(Message, {
                    message: answer('completed'),
                    conversation: 'c1',
                    conversationsUrl: '/c',
                    onAnswer: noop,
                }),
        ],
        [
            'failed',
            () => [
                part(Message, {
                    message: answer('failed'),
                    conversation: 'c1',
                    conversationsUrl: '/c',
                    onAnswer: noop,
                }),
                part(StateLine, { status: 'failed', working: false, onRetry: noop }),
                part(Composer, { status: 'failed', reading: false, onSend: noop, onStop: noop }),
            ],
        ],
        [
            'over the limit',
            () =>
                part(StateLine, {
                    status: undefined,
                    working: false,
                    failure: { message: 'You have sent 10 messages in a minute.', retryAfter: 42 },
                    onRetry: noop,
                }),
        ],
    ])('passes axe %s', async (_, ui) => {
        await render(() => part('section', { 'aria-label': 'Assistant' }, [ui()]));
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });
});
