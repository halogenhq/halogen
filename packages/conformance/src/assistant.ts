import {
    type Conversation,
    type MessageChunk,
    type Proposal,
    type ToolMessagePart,
    type ToolSummary,
} from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
    answer,
    assistantPage,
    at,
    call,
    conversationsUrl,
    metadata,
    question,
    text,
    type Status,
} from './assistant-page';
import { announced, click, find, focus, get, press, said, settle, type } from './harness';
import { posts } from './posts';
import type { Mount } from './scene';
import { screens } from './screens';

const proposal = (id: string, title: string, over: Partial<Proposal> = {}): ToolMessagePart => ({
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
            ...over,
        },
    },
});

const begins: MessageChunk = {
    type: 'start',
    messageId: 'm2',
    messageMetadata: { ...metadata, status: 'running' },
};
const ends = (status: Status): MessageChunk => ({ type: 'finish', messageMetadata: { ...metadata, status } });

export type AssistantOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each thing that the user does with the assistant beside a page: a question and its answer
// as it comes, what a message shares, the proposals that wait and the user's earlier conversations. The suite answers
// the run's stream as the contract has it, and fails as `runCorpus` does, on a console error or an axe violation.
export function runAssistant({ mount }: AssistantOptions): void {
    describe('the assistant', { timeout: 20_000 }, () => {
        const scene = assistantPage(mount);
        const { visits, requests, answers, runs, kept, show, box, open, reopen } = scene;
        const ask = async (words: string) => {
            await type(await box(), words);
            await press(await box(), 'Enter');
        };
        const state = () =>
            within(document.querySelector<HTMLElement>('[data-halogen-assistant]')!).getByRole('status');
        const waiting = () => screen.queryByRole('region', { name: 'Waiting for your answer' });

        describe('has a place beside the page, which', () => {
            const shortcut = () => press(document.activeElement!, 'j', { code: 'KeyJ', ctrlKey: true });

            it('opens from its shortcut, takes the focus from the page, and closes from inside', async () => {
                await show();
                const onPage = await get('button', 'Search');
                await focus(onPage);
                await shortcut();
                await get('region', 'Assistant');
                expect(document.activeElement).toBe(await get('heading', 'Assistant'));
                for (let time = 0; time < 2; time += 1) {
                    await focus(onPage);
                    await shortcut();
                    await waitFor(async () => expect(document.activeElement).toBe(await box()));
                }
                await shortcut();
                expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
                expect(document.activeElement).toBe(onPage);
            });

            it("opens and closes from the top bar's button, wherever the focus is", async () => {
                await show();
                const button = await get('button', 'Open the assistant');
                await click(button);
                await get('region', 'Assistant');
                expect(button.getAttribute('aria-expanded')).toBe('true');
                await click(button);
                expect(screen.queryByRole('region', { name: 'Assistant' })).toBeNull();
            });

            it('gives the focus back to the page on Escape, and closes on it where it lies over the page', async () => {
                await focus(await open());
                await press(await box(), 'Escape');
                expect(document.activeElement).toBe(await get('heading', 'Posts'));
                await get('region', 'Assistant');
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                await focus(await open());
                await get('dialog', 'Assistant');
                await press(await box(), 'Escape');
                await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Assistant' })).toBeNull());
            });
        });

        describe('takes a message, which', () => {
            it('goes with Enter, but breaks the line with Shift and waits while an input method composes', async () => {
                const message = await open();
                expect(message.getAttribute('enterkeyhint'), "a phone's return key").toBe('send');
                await type(message, 'What waits for review?');
                await press(message, 'Enter', { shiftKey: true });
                await press(message, 'Enter', { isComposing: true });
                expect(runs).toEqual([]);
                await press(message, 'Enter');
                expect(runs.map(({ method, url, body }) => [method, url, body])).toEqual([
                    ['POST', conversationsUrl, { text: 'What waits for review?' }],
                ]);
                expect(message.value).toBe('');
            });

            it('stays past the length that the server takes, and says by how much', async () => {
                const message = await open();
                await type(message, 'x'.repeat(10_002));
                expect((await get('button', 'Send')).getAttribute('aria-disabled')).toBe('true');
                screen.getByRole('textbox', { name: 'Message', description: '2 characters too many' });
                await press(message, 'Enter');
                expect(runs).toEqual([]);
                expect(message.value).toHaveLength(10_002);
            });

            it('may be one of the questions to start with', async () => {
                const suggestions = ['What waits for a review?', 'Publish the ready ones'];
                await open({}, { suggestions });
                const list = () => screen.queryByRole('list', { name: 'Questions to start with' });
                const rows = within(list()!).getAllByRole('button');
                expect(rows.map(said)).toEqual(suggestions);
                await scene.audit();
                await focus(rows[1]);
                await click(rows[1]);
                expect(runs.map(({ body }) => body)).toEqual([{ text: 'Publish the ready ones' }]);
                expect(list()).toBeNull();
                await find({ text: 'Publish the ready ones' });
                expect(document.activeElement, 'the question that had the focus left').toBe(await box());
            });
        });

        describe('shares the page with a message, which', () => {
            const title = { component: 'TextInput', name: 'title', label: 'Title', required: false };
            const openToAi = { openToAi: true };
            const form = { ...openToAi, form: { columns: {}, components: [title] } } as object;
            const chips = () => {
                const group = screen.queryByRole('group', { name: 'Shared with the message' });
                if (!group) return [];
                const buttons = within(group).getAllByRole('button');
                return buttons.map((chip) => `${said(chip)} ${chip.getAttribute('aria-pressed')}`).sort();
            };
            const shared = async () => {
                await ask('Tighten it');
                return (runs.at(-1)!.body as { context?: unknown }).context;
            };

            it('takes the list until the user takes it off, and a selection once the user turns it on', async () => {
                const publish = { name: 'publish', label: 'Publish', requiresConfirmation: false };
                const table = { ...posts.table, toolbarActions: [publish] };
                await open({ resource: { ...openToAi, table } });
                await click(await get('checkbox', 'Select Rust in production'));
                await click(await get('checkbox', 'Select Async traits'));
                await waitFor(() => expect(chips()).toEqual(['Posts true', 'Selected posts false']));
                const [list, selection] = [await get('button', 'Posts'), await get('button', 'Selected posts')];
                expect(list.querySelector('svg'), 'more than its color tells it apart').not.toBeNull();
                expect(selection.querySelector('svg')).toBeNull();
                await click(selection);
                await click(list);
                await scene.audit();
                expect(await shared()).toEqual([
                    { type: 'selection', resource: 'posts', selection: { keys: ['1', '2'] }, query: '' },
                ]);
            });

            it("takes the record, and the form once the user turns it on, but not the next record's", async () => {
                const record = (id: number) => ({ id, title: `Post ${id}`, status: 'draft' });
                await open({ page: 'edit', resource: form, record: record(12) });
                expect(chips()).toEqual(['Post 12 true', 'This form false']);
                await click(await get('button', 'This form'));
                const context = await shared();
                expect(context).toHaveLength(2);
                expect(context).toEqual(
                    expect.arrayContaining([
                        { type: 'record', resource: 'posts', key: '12' },
                        { type: 'form', resource: 'posts', key: '12', values: { title: 'Post 12' } },
                    ]),
                );
                await open({ page: 'edit', resource: form, record: record(14) });
                expect(chips()).toEqual(['Post 14 true', 'This form false']);
                expect(await shared()).toEqual([{ type: 'record', resource: 'posts', key: '14' }]);
            });

            it("names a nested resource's parent, and nothing of a resource that isn't open to it", async () => {
                const nested = { slug: 'meetups/12/agenda-items', navigationLabel: 'Agenda items' };
                await open({ resource: { ...nested, ...openToAi } });
                expect(await shared()).toEqual([{ type: 'list', resource: 'agenda-items', parent: '12', query: '' }]);
                await open({ resource: nested });
                expect(chips()).toEqual([]);
                expect(await shared()).toBeUndefined();
                await open({ page: 'view', resource: nested });
                expect(chips()).toEqual([]);
            });
        });

        describe('answers, and', () => {
            it('holds the place of the answer until its text comes, and reads it out once, as it ends', async () => {
                await open();
                await ask('Which posts wait?');
                const region = await get('region', 'Conversation');
                expect(region.tabIndex, 'the keyboard scrolls it').toBe(0);
                const thread = within(region);
                expect(said(thread.getByRole('article'))).toContain('Which posts wait?');
                thread.getByText('Working…');
                // The answer is read out as a whole, so the log itself stays quiet.
                expect(screen.getByRole('log').getAttribute('aria-live')).toBe('off');
                expect(said(state()), 'the state line, there before it says anything').toBe('');
                await waitFor(() => expect(announced()).toContain('Working…'));
                await scene.audit();

                const [run] = runs;
                await run.write(begins, { type: 'start-step' });
                thread.getByText('Working…');
                await run.write({ type: 'text-start', id: 'x1' }, { type: 'text-delta', id: 'x1', delta: 'Two posts' });
                await waitFor(() => thread.getByText('Two posts'));
                expect(thread.queryByText('Working…')).toBeNull();
                await run.write({ type: 'text-delta', id: 'x1', delta: ' are **ready**.' });
                await waitFor(() => thread.getByText('Two posts are **ready**.'));
                expect(announced().join(), 'never each word').not.toContain('Two posts');
                await run.write({ type: 'text-end', id: 'x1' }, { type: 'finish-step' }, ends('completed'));
                await run.end();
                await waitFor(() => expect(thread.getByText('ready').tagName).toBe('STRONG'));
                await waitFor(() => expect(announced()).toContain('The assistant answered: Two posts are ready.'));
                expect(localStorage.getItem(kept)).toBe('c1');
            });

            it('stops as the user asks, with the focus on the button that sends again', async () => {
                await open();
                await ask('Which posts wait?');
                const [run] = runs;
                await run.write(begins, { type: 'start-step' }, { type: 'text-start', id: 'x1' });
                await run.write({ type: 'text-delta', id: 'x1', delta: 'Two **posts**' });
                const stop = await get('button', 'Stop');
                await focus(stop);
                await click(stop);
                expect(requests.map(({ method, url }) => [method, url])).toEqual([
                    ['delete', `${conversationsUrl}/c1/run`],
                ]);
                await run.write({ type: 'abort' } as MessageChunk, ends('stopped'));
                await run.end();
                const send = await get('button', 'Send');
                expect(document.activeElement).toBe(send);
                expect(send.getAttribute('aria-disabled')).toBe('true');
                await click(send);
                expect(runs).toHaveLength(1);
                expect(said(state())).toBe('Stopped');
                expect(screen.getByText('posts').tagName, 'what came is drawn as Markdown').toBe('STRONG');
            });

            it('says when a refused message may go again', async () => {
                await open();
                await ask('Which posts wait?');
                await runs[0].refuse(429, 'You have sent 10 messages in a minute.', { 'retry-after': '42' });
                await waitFor(() =>
                    expect(said(state())).toBe('You have sent 10 messages in a minute. Try again in 42 seconds'),
                );
                expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
                await scene.audit();
            });

            it('asks a failed question again, and says what a step failed with', async () => {
                const errorText = 'Posts are closed to you.';
                const failed = call({ state: 'output-error', output: undefined, errorText });
                const thread = await reopen([question('Which posts wait?'), answer('failed', failed)]);
                thread.getByRole('button', { name: 'list-records', description: errorText });
                expect(said(state())).toBe("The assistant isn't available. Try again later.");
                await scene.audit();
                await click(thread.getByRole('button', { name: 'Try again' }));
                expect(runs.map(({ url, body }) => [url, body])).toEqual([
                    [`${conversationsUrl}/c1/messages`, { text: 'Which posts wait?' }],
                ]);
                expect(document.activeElement).toBe(await box());
            });

            it('draws Markdown with links within the panel alone, between the steps that it took', async () => {
                const words = '**Two** wait: [one](/admin/posts/1) and [another](https://evil.example)';
                const thread = await reopen([
                    question('Which posts wait?'),
                    answer('completed', call(), text(words), call({ toolCallId: 't2', output: { summary: 'Read 1' } })),
                ]);
                thread.getByRole('heading', { name: 'Assistant' });
                const link = thread.getByRole<HTMLAnchorElement>('link', { name: 'one' });
                expect(link.pathname).toBe('/admin/posts/1');
                expect(thread.queryByRole('link', { name: 'another' })).toBeNull();
                expect(thread.getByText('Two').tagName).toBe('STRONG');
                expect(said(thread.getAllByRole('article').at(-1))).toMatch(/Listed 2 posts.*Two wait.*Read 1/);
                await scene.audit();
            });

            it('says so where nothing came back', async () => {
                const thread = await reopen([question('Which posts wait?'), answer('completed', text(' '))]);
                thread.getByText('No answer came back. Try again.');
            });

            it('opens a step to its arguments, their JSON and what the AI provider received', async () => {
                const input = {
                    resource: 'posts',
                    filters: { stage: 'review' },
                    columns: ['title', 'stage'],
                    search: '',
                };
                const thread = await reopen([question('Which posts wait?'), answer('completed', call({ input }))]);
                await click(thread.getByRole('button', { name: 'Listed 2 posts' }));
                const terms = await thread.findAllByRole('term');
                expect(terms.map((term) => [said(term), said(term.nextElementSibling)])).toEqual([
                    ['resource', 'posts'],
                    ['filters.stage', 'review'],
                    ['columns', 'title, stage'],
                    ['search', 'Empty'],
                ]);
                const json = thread.getByRole('group', { name: 'Details' });
                expect(terms[0].compareDocumentPosition(json) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
                expect(JSON.parse(json.textContent!)).toEqual(input);
                const sent = await thread.findByRole('group', { name: 'Sent to the AI' });
                expect(JSON.parse(sent.textContent!)).toEqual({ total: 2 });
                expect(requests.at(-1)!.url).toBe(`${conversationsUrl}/c1/calls/t1`);
                await scene.audit();
            });

            it('shows a step at work while the run goes on, which opens once the run stopped', async () => {
                await open();
                await ask('Which posts wait?');
                const [run] = runs;
                const { toolCallId, toolName, input } = call();
                await run.write(begins, { type: 'start-step' }, {
                    type: 'tool-input-available',
                    dynamic: true,
                    title: 'List posts',
                    toolCallId,
                    toolName,
                    input,
                } as MessageChunk);
                await find({ text: 'List posts' });
                expect(screen.queryByRole('button', { name: 'List posts' })).toBeNull();
                await run.write(ends('interrupted'));
                await run.end();
                await get('button', 'List posts');
                expect(said(state())).toBe('The answer was cut off. Ask again.');
            });
        });

        describe('runs an action, whose step', () => {
            const approved = (output: Partial<ToolSummary> = {}) =>
                call({
                    toolName: 'run-action',
                    output: {
                        summary: 'Approved 2 comments',
                        records: [{ title: 'Great read', url: '/admin/comments/4/edit' }, { title: 'Thanks' }],
                        undo: { action: 'unapprove', expiresAt: new Date(Date.now() + 60_000).toISOString() },
                        notification: {
                            status: 'success',
                            title: 'Approved',
                            actions: [
                                { name: 'open', label: 'Open the list', url: '/admin/comments' },
                                { name: 'unapprove', label: 'Unapprove', runUrl: '/admin/undo/u1' },
                            ] as never,
                        },
                        ...output,
                    },
                });
            const undone = async (toolCallId: string, run: object) => {
                const detail = { flash: { undone: { conversationId: 'c1', toolCallId, undone: run } } };
                document.dispatchEvent(new CustomEvent('inertia:flash', { detail }));
                await settle();
            };

            it('opens to its records, and gives up its Undo until the server kept it', async () => {
                const thread = await reopen([question('Approve both'), answer('completed', approved())]);
                const step = thread.getByRole('button', { name: 'Approved 2 comments' });
                await click(step);
                const record = await thread.findByRole<HTMLAnchorElement>('link', { name: 'Great read' });
                expect(record.pathname).toBe('/admin/comments/4/edit');
                expect(thread.getAllByRole('listitem').map(said)).toEqual(['Great read', 'Thanks']);
                await scene.audit();
                const undo = thread.getByRole('button', { name: 'Unapprove' });
                await focus(undo);
                await click(undo);
                const [run] = visits;
                expect([run.method, run.path]).toEqual(['post', '/admin/undo/u1']);
                expect(thread.queryByRole('button', { name: 'Unapprove' })).toBeNull();
                expect(document.activeElement).toBe(step);
                expect(said(step), 'nothing says so before the server').toBe('Approved 2 comments');
                run.options.onHttpException?.({ status: 500, headers: { 'halogen-undo': 'kept' } } as never);
                await thread.findByRole('button', { name: 'Unapprove' });
            });

            it('says what was undone, and reads it out as it happens', async () => {
                const thread = await reopen([question('Approve both'), answer('completed', approved())]);
                thread.getByRole('button', { name: 'Unapprove' });
                await undone('t1', { restored: 3, kept: 2, refused: 0 });
                await thread.findByRole('button', { name: 'Approved 2 comments, 3 of 5 undone' });
                expect(thread.queryByRole('button', { name: 'Unapprove' })).toBeNull();
                thread.getByRole('link', { name: 'Open the list' });
                await waitFor(() => expect(announced()).toContain('Approved 2 comments, 3 of 5 undone'));
            });

            it('reads out nothing of a run that was undone before', async () => {
                const before = approved({ undone: { restored: 0, kept: 1, refused: 0 } });
                const thread = await reopen([question('Approve both'), answer('completed', before)]);
                thread.getByRole('button', { name: 'Approved 2 comments, nothing undone' });
                await new Promise((resolve) => setTimeout(resolve, 150));
                await settle();
                expect(announced().join()).not.toContain('Approved');
            });

            it('stops offering its Undo as its time passes', async () => {
                const expiresAt = new Date(Date.now() + 1500).toISOString();
                const passing = approved({ undo: { action: 'unapprove', expiresAt } });
                const thread = await reopen([question('Approve both'), answer('completed', passing)]);
                thread.getByRole('button', { name: 'Unapprove' });
                await waitFor(() => expect(thread.queryByRole('button', { name: 'Unapprove' })).toBeNull(), {
                    timeout: 3000,
                });
                thread.getByRole('button', { name: 'Approved 2 comments' });
            });
        });

        describe('asks before it writes, and', () => {
            const card = () => within(waiting()!);
            const propose = async (...calls: ToolMessagePart[]) => {
                await scene.clear();
                return reopen([question('Publish the ready ones'), answer('awaitingApproval', ...calls)]);
            };
            const sent = () => runs.map(({ method, url, body }) => [method, url, body]);
            const both = () => [proposal('a1', 'Rust in production'), proposal('a2', 'Go 1.27')];

            it("shows the server's words and each field's old and proposed value", async () => {
                await propose(...both());
                card().getByText('Publish “Rust in production”');
                // Each proposal's buttons share their names, so its line describes them.
                card().getByRole('button', { name: 'Approve', description: 'Publish “Go 1.27”' });
                card().getByRole('button', { name: 'Decline', description: 'Publish “Rust in production”' });
                expect(said(waiting())).toContain('ready → published');
                expect(said(state())).toBe('Waiting for your answer');
                await scene.audit();
                await click(card().getByRole('button', { name: 'Approve all' }));
                const answers = [
                    { id: 'a1', approved: true },
                    { id: 'a2', approved: true },
                ];
                expect(sent()).toEqual([['POST', `${conversationsUrl}/c1/approvals`, { answers }]]);
            });

            it('keeps each answer until the last one, as the step goes on once all are answered', async () => {
                await propose(...both());
                const [, second] = card().getAllByRole('button', { name: 'Decline' });
                await click(second);
                expect(runs).toEqual([]);
                expect(second.getAttribute('aria-pressed')).toBe('true');
                await click(card().getAllByRole('button', { name: 'Approve' })[0]);
                expect(runs.map(({ body }) => body)).toEqual([
                    {
                        answers: [
                            { id: 'a1', approved: true },
                            { id: 'a2', approved: false },
                        ],
                    },
                ]);
            });

            it("shows an action's input under its labels, and a secret's proposed value alone", async () => {
                await propose(
                    proposal('a3', 'Rust in production', {
                        changes: [{ field: 'api_token', label: 'API token', old: null, new: 'tok_51', masked: true }],
                        input: [{ field: 'published_at', label: 'Publish at', value: '2027-01-05T02:00:00Z' }],
                    }),
                );
                expect(said(waiting())).toMatch(/Publish at ?2027-01-05T02:00:00Z/);
                expect(said(waiting())).toContain('tok_51, replaces a hidden value');
            });

            it('writes an amount of money, a date and a time as the form does', async () => {
                const money = { component: 'TextInput', required: false, currency: 'USD', minorUnits: true } as const;
                const picker = { component: 'DateTimePicker', required: false, inputWidth: '10rem' } as const;
                const [old, late] = ['2026-03-04T18:30:00Z', '2026-03-04T19:00:00Z'];
                const day = { ...picker, name: 'publish_on', label: 'Publish on', withoutTime: true };
                const moment = { ...picker, name: 'call_at', label: 'Call at', timezone: 'Asia/Ho_Chi_Minh' };
                const fee = { ...money, name: 'fee', label: 'Fee' };
                const bonus = { ...money, name: 'bonus', label: 'Bonus' };
                await propose(
                    proposal('a4', 'Rust in production', {
                        changes: [
                            { field: 'fee', label: 'Fee', old: 1999, new: 2500, component: fee },
                            { field: 'publish_on', label: 'Publish on', old: null, new: '2026-03-04', component: day },
                            { field: 'call_at', label: 'Call at', old, new: late, component: moment },
                        ],
                        input: [{ field: 'bonus', label: 'Bonus', value: 700, component: bonus }],
                    }),
                );
                expect(said(waiting())).toContain('$19.99 → $25.00');
                expect(said(waiting())).toMatch(/Bonus ?\$7\.00/);
                expect(said(waiting())).toContain('→ Mar 4, 2026');
                expect(said(waiting())).toMatch(/Mar 5, 2026, 1:30 AM → Mar 5, 2026, 2:00 AM/);
            });

            it('names its one record in its line alone, over what tells the record apart', async () => {
                const records = [{ title: 'Rust in production', description: 'What changed in the queue.' }];
                await propose(proposal('a5', 'Rust in production', { records }));
                expect(card().queryByRole('list')).toBeNull();
                expect(card().getAllByText(/Rust in production/)).toHaveLength(1);
                card().getByText('What changed in the queue.');
            });

            it('names five records, links them, counts the rest, and says whether it can be undone', async () => {
                const records = Array.from({ length: 7 }, (_, index) => ({
                    title: `Comment ${index + 1}`,
                    description: `Line ${index + 1}`,
                    url: `/admin/comments/${index + 1}`,
                }));
                const many = { summary: 'Approve 12 comments', records, count: 12 };
                await propose(proposal('a6', '', { ...many, undoable: true }));
                const items = card().getAllByRole('listitem').map(said);
                expect(items).toHaveLength(6);
                expect(items[0]).toMatch(/^Comment 1 ?Line 1$/);
                expect(items[5]).toBe('and 7 more records');
                card().getByText('You can undo this');
                await scene.audit();
                await click(card().getByRole('link', { name: 'Comment 2' }));
                expect(
                    visits.map(({ path }) => path),
                    "a visit keeps the panel's state",
                ).toEqual(['/admin/comments/2']);
                await propose(proposal('a6', '', { ...many, undoable: false }));
                card().getByText("This can't be undone");
                await propose(proposal('a6', '', { ...many, records: records.slice(0, 1), count: 40 }));
                expect(card().getAllByRole('listitem').map(said)[1]).toBe('and 39 more records');
                expect(card().queryByText(/undo/), "a save's own card says nothing of it").toBeNull();
            });

            it('leaves a line of the answer, which takes the focus from the card', async () => {
                await propose(proposal('a7', 'Rust in production'));
                const decline = card().getByRole('button', { name: 'Decline' });
                await focus(decline);
                await click(decline);
                expect(waiting()).toBeNull();
                expect(said(document.activeElement)).toBe('You declined: Publish “Rust in production”');
            });

            it('opens the line of an answer to the records that it named', async () => {
                const answered = (id: string, approved: boolean) => {
                    const records = [{ title: 'Comment by Thu Ha', description: 'Great read.' }];
                    const part = proposal(id, '', { summary: `Approve ${id}`, records, count: 10 });
                    const outcome = approved
                        ? { state: 'output-available' as const, output: { summary: 'Ran Approve' } }
                        : { state: 'output-denied' as const };
                    return { ...part, ...outcome, approval: { ...part.approval!, approved } } as ToolMessagePart;
                };
                const thread = await propose(answered('a8', true), answered('a9', false));
                expect(waiting()).toBeNull();
                thread.getByRole('button', { name: 'You declined: Approve a9' });
                thread.getByRole('button', { name: 'Ran Approve' });
                expect(thread.queryByText('Comment by Thu Ha')).toBeNull();
                await click(thread.getByRole('button', { name: 'You approved: Approve a8' }));
                await thread.findByText('Comment by Thu Ha');
                const [record, more] = thread.getAllByRole('listitem').map(said);
                expect(record).toMatch(/^Comment by Thu Ha ?Great read\.$/);
                expect(more).toBe('and 9 more records');
            });
        });

        describe("keeps the user's conversations, which", () => {
            const LONG =
                'Which posts by the guest writers of the spring issue still wait for a second read by an editor';
            let conversations: Conversation[];
            let isDown: boolean;
            const refuse = (status: number) => {
                throw new HttpResponseError('Refused', { status, headers: {}, data: '{}' });
            };
            beforeEach(() => {
                isDown = false;
                conversations = [
                    { id: 'c1', title: LONG, lastMessageAt: at },
                    { id: 'c2', title: 'Slow pages', lastMessageAt: at, status: 'running' },
                    { id: 'c3', title: 'New writers', lastMessageAt: at, status: 'awaitingApproval' },
                ];
                // Two a page.
                answers(({ method, url, params, data }) => {
                    if (isDown) return refuse(500);
                    const id = url.slice(conversationsUrl.length + 1);
                    if (!id) {
                        const from = conversations.findIndex((each) => each.id === params?.cursor) + 1;
                        const page = conversations.slice(from, from + 2);
                        const more = conversations.length > from + 2;
                        return { data: page, ...(more && { nextCursor: page[1].id }) };
                    }
                    const found = conversations.find((each) => each.id === id);
                    if (!found) return refuse(404);
                    if (method === 'patch') return Object.assign(found, data);
                    if (method === 'delete') conversations = conversations.filter((each) => each !== found);
                    return { conversation: found, messages: [question(`Asked in ${id}`)] };
                });
            });
            const list = async () => {
                await click(await get('button', 'Conversations'));
                return within(await get('dialog', 'Conversations'));
            };
            const row = (name: RegExp) => screen.findByRole('button', { name }, { timeout: 5000 });
            const act = async (title: string, name: 'Rename' | 'Delete') => {
                await click(await get('button', `Open actions for ${title}`));
                await click(await get('menuitem', name));
            };

            it('opens again the one that the browser keeps, until the user starts another', async () => {
                localStorage.setItem(kept, 'c1');
                let respond: (answer: object) => void = () => {};
                answers(() => new Promise((resolve) => (respond = resolve)));
                await open({}, { suggestions: ['What waits?'] });
                const start = () => screen.queryByRole('list', { name: 'Questions to start with' });
                expect(requests.map(({ url }) => url)).toEqual([`${conversationsUrl}/c1`]);
                expect(start(), 'not while it loads').toBeNull();
                respond({
                    conversation: conversations[0],
                    messages: [question('Which posts wait?'), answer('completed', text('Two posts wait.'))],
                });
                await find({ text: 'Two posts wait.' });
                expect(start()).toBeNull();
                await new Promise((resolve) => setTimeout(resolve, 150));
                await settle();
                expect(announced().join(), 'the user saw the answer before').not.toContain('answered');
                const restart = await get('button', 'New conversation');
                await focus(restart);
                await click(restart);
                expect(start()).not.toBeNull();
                expect(document.activeElement).toBe(await box());
                expect(localStorage.getItem(kept)).toBeNull();
            });

            it('are listed with their state, and open in place of the thread', async () => {
                await open();
                await list();
                await waitFor(async () => expect(said(await row(/^Slow pages/))).toContain('Working…'));
                const time = (await row(/^Which posts by/)).querySelector('time');
                expect(new Date(time!.dateTime)).toEqual(new Date(at));
                await scene.audit();
                await click(await row(/^Which posts by/));
                await find({ text: 'Asked in c1' });
                expect(document.activeElement).toBe(await box());
                expect(localStorage.getItem(kept)).toBe('c1');
                await list();
                expect((await row(/^Which posts by/)).getAttribute('aria-current')).toBe('true');
            });

            it('show more from the page after, with the focus on the first that comes', async () => {
                await open();
                const popup = await list();
                await click(await popup.findByRole('button', { name: 'Show more' }));
                const first = await row(/^New writers/);
                await waitFor(() => expect(document.activeElement).toBe(first));
                expect(said(first)).toContain('Waiting for your answer');
                expect(popup.queryByRole('button', { name: 'Show more' })).toBeNull();
            });

            it('take a new title', async () => {
                await open();
                await list();
                await act('Slow pages', 'Rename');
                const dialog = within(await get('dialog', 'Rename'));
                await type(dialog.getByRole('textbox', { name: 'Title' }), 'Page speed');
                await click(dialog.getByRole('button', { name: 'Rename' }));
                await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Rename' })).toBeNull());
                await row(/^Page speed/);
                expect(conversations[1].title).toBe('Page speed');
            });

            it('go once the user confirms, and the open one leaves an empty thread', async () => {
                localStorage.setItem(kept, 'c1');
                await open();
                await find({ text: 'Asked in c1' });
                await list();
                await act(LONG, 'Delete');
                const dialog = within(await get('alertdialog', `Delete ${LONG}?`));
                expect(conversations).toHaveLength(3);
                await click(dialog.getByRole('button', { name: 'Delete' }));
                await waitFor(() => expect(screen.queryByText('Asked in c1')).toBeNull());
                expect(conversations.map(({ id }) => id)).toEqual(['c2', 'c3']);
                expect(localStorage.getItem(kept)).toBeNull();
                await waitFor(() => expect(announced()).toContain('Conversation deleted'));
                const next = await row(/^Slow pages/);
                await waitFor(() => expect(document.activeElement).toBe(next));
            });

            it('say that there are none, that they failed to load, and that one is gone', async () => {
                await open();
                isDown = true;
                const popup = await list();
                expect(said(await popup.findByRole('alert'))).toBe("Couldn't load your conversations");
                isDown = false;
                await click(popup.getByRole('button', { name: 'Try again' }));
                const gone = await row(/^Slow pages/);
                expect(popup.queryByRole('alert')).toBeNull();
                conversations = [];
                await click(gone);
                await find({ text: 'This conversation was deleted' });
                expect(localStorage.getItem(kept)).toBeNull();
                await list();
                await find({ text: 'No conversations yet' });
            });
        });
    });

    screens(mount);
}
