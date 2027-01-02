import type {
    Action,
    ActionGroup,
    ActionItem,
    ActionModal,
    BulkActionNames,
    Column,
    RecordActionState,
    Resource,
} from '@halogenhq/core';
import { followPage, managerProp } from '@halogenhq/core';
import { HttpResponseError, router } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    choose,
    chooseFiles,
    click,
    described,
    find,
    focus,
    get,
    labelled,
    message,
    press,
    recordVisits,
    reply,
    said,
    server,
    settle,
    stage,
    tabTo,
    type,
} from './harness';
import { posts, records, row } from './posts';
import { listProps } from './scene-page';
import { scenePage, type ActionScene, type ListScene, type Mount } from './scene';

const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false };

const publish: Action = {
    name: 'publish',
    label: 'Publish',
    requiresConfirmation: true,
    modalHeading: 'Publish the post?',
    modalSubmitActionLabel: 'Publish now',
};

// Its modal depends on the record, which the server words and fills.
const schedule: Action = {
    name: 'schedule',
    label: 'Schedule',
    requiresConfirmation: false,
    recordModal: true,
    modalHeading: 'Schedule the post',
    modalSubmitActionLabel: 'Schedule',
    schema: [{ component: 'TextInput', name: 'note', label: 'Note' }],
};

const sync: Action = { name: 'sync', label: 'Sync feeds', requiresConfirmation: false, resourceAction: true };

function list(recordActions: Action[], toolbarActions: Action[] = []): ListScene {
    return { resource: { ...posts, table: { ...posts.table, recordActions, toolbarActions } }, records };
}

// The header of the first record's page, whose action the scene opens as it shows.
const header: ActionScene = {
    resource: posts,
    record: records[0],
    actions: [
        {
            name: 'feature',
            label: 'Feature',
            requiresConfirmation: false,
            modalHeading: 'Feature the post',
            modalSubmitActionLabel: 'Feature on the front page',
            schema: [{ component: 'TextInput', name: 'note', label: 'Note' }],
        },
    ],
    open: 'feature',
};

async function trigger(title: string, label: string): Promise<HTMLElement> {
    return within(await row(title)).findByRole('button', { name: label }, { timeout: 5000 });
}

export type ActionsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each way that an action runs: at once, after a confirmation, from its modal's form, from a
// modal that reads its record first, and from the page's address. The page has no server, so the suite reads the
// visits that the panel asks Inertia's router for, and answers the reads of the modals through Inertia's HTTP client,
// both of which every renderer's adapter shares. Each test fails as `runCorpus`'s do, on a console error or an axe
// violation.
export function runActions({ mount }: ActionsOptions): void {
    describe('an action', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { requests: reads, answers, holds } = server();
        // What the server reads of a modal's record.
        const answer = (modal: ActionModal | object) => answers(() => modal);
        beforeEach(() => answer({}));

        it('runs at its endpoint on the record as its trigger is pressed, when it has no modal', async () => {
            await scene.show(list([feature]));
            fireEvent.click(await trigger('Async traits', 'Feature'));
            await waitFor(() => expect(visits).toHaveLength(1));
            const [run] = visits;
            expect([run.method, run.path]).toEqual(['post', '/admin/posts/2/actions/feature']);
            expect(run.data).toEqual({});
            await scene.audit();
        });

        it("runs at the resource's endpoint from the list's toolbar, when it runs on no record", async () => {
            await scene.show(list([], [sync]));
            const [button] = await find({ role: 'button', name: 'Sync feeds' });
            fireEvent.click(button);
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['post', '/admin/posts/actions/sync']);
            await scene.audit();
        });

        it('asks for confirmation first, and runs once the user confirms', async () => {
            await scene.show(list([publish]));
            fireEvent.click(await trigger('Rust in production', 'Publish'));
            const [dialog] = await find({ role: 'alertdialog', name: 'Publish the post?' });
            expect(visits, 'nothing runs before the user confirms').toEqual([]);
            expect(reads, 'the modal shows nothing of its record').toEqual([]);
            fireEvent.click(within(dialog).getByRole('button', { name: 'Publish now' }));
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['post', '/admin/posts/1/actions/publish']);
            await scene.audit();
        });

        it('runs nothing as the user cancels, and gives the focus back to its trigger', async () => {
            await scene.show(list([publish]));
            const button = await trigger('Rust in production', 'Publish');
            fireEvent.click(button);
            const [dialog] = await find({ role: 'alertdialog', name: 'Publish the post?' });
            fireEvent.click(within(dialog).getByRole('button', { name: message({ message: 'actions.cancel' }) }));
            await waitFor(() => expect(dialog.isConnected).toBe(false));
            await waitFor(() => expect(document.activeElement).toBe(button));
            expect(visits).toEqual([]);
            await scene.audit();
        });

        it("posts its modal's form as the run's input", async () => {
            await scene.show(header);
            const [dialog] = await find({ role: 'dialog', name: 'Feature the post' });
            fireEvent.input(within(dialog).getByRole('textbox', { name: 'Note' }), { target: { value: 'Lead story' } });
            fireEvent.click(within(dialog).getByRole('button', { name: 'Feature on the front page' }));
            await waitFor(() => expect(visits).toHaveLength(1));
            const [run] = visits;
            expect([run.method, run.path]).toEqual(['post', '/admin/posts/1/actions/feature']);
            expect(run.data).toEqual({ note: 'Lead story' });
            await scene.audit();
        });

        it('reads what its modal shows of the record each time it opens, as the server words and fills it', async () => {
            answer({ heading: 'Schedule “Async traits”', fill: { note: 'For Friday' } });
            await scene.show(list([schedule]));
            const button = await trigger('Async traits', 'Schedule');
            fireEvent.click(button);
            const [dialog] = await find({ role: 'dialog', name: 'Schedule “Async traits”' });
            await waitFor(() =>
                expect(within(dialog).getByRole('textbox', { name: 'Note' })).toHaveProperty('value', 'For Friday'),
            );
            expect(reads.map(({ method, url, params }) => [method, url, params])).toEqual([
                ['get', '/admin/posts/2/action-modal', { action: 'schedule' }],
            ]);
            fireEvent.click(within(dialog).getByRole('button', { name: message({ message: 'actions.cancel' }) }));
            await waitFor(() => expect(dialog.isConnected).toBe(false));

            fireEvent.click(button);
            const [again] = await find({ role: 'dialog', name: 'Schedule “Async traits”' });
            expect(reads, 'the record may have changed since').toHaveLength(2);
            fireEvent.click(within(again).getByRole('button', { name: 'Schedule' }));
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].path, visits[0].data]).toEqual([
                '/admin/posts/2/actions/schedule',
                { note: 'For Friday' },
            ]);
            await scene.audit();
        });

        it("names the choices that its modal's selects start with, by default and as the record fills them", async () => {
            const month = (value: string): Action => ({
                name: 'statement',
                label: 'Statement',
                requiresConfirmation: false,
                modalHeading: 'Open the statement',
                schema: [{ component: 'Select', name: 'month', label: 'Month', searchResults: true, default: value }],
                optionLabels: { month: 'December' },
            });
            const shown = async () => {
                const [dialog] = await find({ role: 'dialog', name: 'Open the statement' });
                return within(dialog).findByRole<HTMLInputElement>('combobox', { name: 'Month' });
            };
            await scene.show(list([month('2026-12')]));
            fireEvent.click(await trigger('Async traits', 'Statement'));
            await waitFor(async () => expect((await shown()).value).toBe('December'));
            await scene.audit();
            await scene.clear();

            answer({ fill: { month: '2026-11' }, optionLabels: { month: 'November' } });
            await scene.show(list([{ ...month('2026-12'), recordModal: true }]));
            fireEvent.click(await trigger('Async traits', 'Statement'));
            await waitFor(async () => expect((await shown()).value).toBe('November'));
        });

        it("opens from the page's address on the record it names, once the server authorizes it, and runs as confirmed", async () => {
            history.replaceState(null, '', '/admin/posts?action=publish&record=2');
            try {
                await scene.show(list([publish]));
                const [dialog] = await find({ role: 'alertdialog', name: 'Publish the post?' });
                expect(reads.map(({ url, params }) => [url, params])).toEqual([
                    ['/admin/posts/2/action-modal', { action: 'publish' }],
                ]);
                fireEvent.click(within(dialog).getByRole('button', { name: 'Publish now' }));
                await waitFor(() => expect(visits.filter(({ method }) => method === 'post')).toHaveLength(1));
                const run = visits.find(({ method }) => method === 'post')!;
                expect(run.path).toBe('/admin/posts/2/actions/publish');
                await scene.audit();
            } finally {
                history.replaceState(null, '', '/');
                localStorage.clear();
            }
        });

        // The page's address, which an action's link names, and what the browser keeps of the list.
        const address = (url: string) => history.replaceState(null, '', url);
        afterEach(() => {
            address('/');
            localStorage.clear();
        });
        const push = async (name: string | RegExp) => click(await get('button', name));
        const runs = () => visits.filter(({ method }) => method === 'post');
        const ran = () => runs().map(({ path }) => path);
        // The built-in actions of a row are in its menu.
        const pick = async (name: string) => {
            await push('Open actions for Rust in production');
            await click(await get('menuitem', name));
        };
        const confirm = async (heading: string | RegExp, submit: string) => {
            const dialog = within(await get('alertdialog', heading));
            await click(dialog.getByRole('button', { name: submit }));
        };
        const items = async () => (await screen.findAllByRole('menuitem')).map(said);

        type States = Record<string, RecordActionState>;
        const index = (
            shown: Partial<Resource['table']>,
            page: Record<string, unknown> = {},
            headerActions: ActionItem[] = [],
            rows = records,
        ) =>
            scene.show({
                resourcePage: 'index',
                resource: { ...posts, table: { ...posts.table, ...shown } },
                records: rows,
                headerActions,
                props: { page },
            });
        // The list of one record, which holds `recordActions` as `states` say.
        const onRow = async (recordActions: ActionItem[], states: States) => {
            await index({ recordActions }, { recordActions: { '1': states } }, [], records.slice(0, 1));
            await row('Rust in production');
        };
        const patched = (props: object) => runs().at(-1)!.options.optimistic!(props as never);

        const exporting: Action = {
            name: 'export',
            label: 'Export',
            requiresConfirmation: false,
        };
        const exporter = {
            columns: [
                { name: 'title', label: 'Title', selected: true },
                { name: 'user__name', label: 'Author', selected: true },
                { name: 'reading_time', label: 'Reading time' },
            ],
            formats: ['csv', 'xlsx'],
        } as unknown as Resource['table']['exporter'];
        const narrowed = { url: '/admin/posts?search=rust&sort=-title&page=3&per_page=25' };

        describe('on a row', () => {
            const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };
            const review: Action = { name: 'publish', label: 'Publish', requiresConfirmation: true };
            const edit: Action = { name: 'edit', label: 'Edit', requiresConfirmation: false };
            const destroy: Action = {
                name: 'delete',
                label: 'Delete',
                requiresConfirmation: true,
                color: 'danger',
            };
            const handOver: Action = {
                name: 'hand-over',
                label: 'Change author',
                requiresConfirmation: false,
                schema: [{ component: 'TextInput', name: 'reason', label: 'Reason', required: true }],
                modalHeading: 'Hand the post over',
                modalDescription: 'The new author can edit it.',
                modalSubmitActionLabel: 'Hand over',
            };

            it('shows where the record has a state for it, and stays busy under its label while it runs', async () => {
                await onRow([archive, review], { archive: {} });
                expect(screen.queryByRole('button', { name: 'Publish' })).toBeNull();
                const trigger = await get('button', 'Archive');
                await click(trigger);
                expect(ran()).toEqual(['/admin/posts/1/actions/archive']);
                expect([trigger.getAttribute('aria-busy'), said(trigger)]).toEqual(['true', 'Archive']);
            });

            it('says why it is disabled, as its description and as the user presses it', async () => {
                await onRow([archive], { archive: { disabled: true, tooltip: 'Archived notes stay.' } });
                const trigger = await get('button', 'Archive');
                expect(trigger.getAttribute('aria-disabled')).toBe('true');
                expect(described(trigger)).toBe('Archived notes stay.');
                await click(trigger);
                expect(said(await get('dialog'))).toBe('Archived notes stay.');
                expect(visits).toEqual([]);
                await scene.clear();
                const icon: Action = { ...archive, view: 'iconButton', icon: 'archive' };
                await onRow([{ ...icon, badge: { label: '3' } }], { archive: { disabled: true } });
                const named = await get('button', /^Archive/);
                expect([named.getAttribute('aria-disabled'), said(named)]).toEqual(['true', '3']);
            });

            it("shows the policy's denial in a toast rather than running", async () => {
                await onRow([archive], { archive: { authorizationNotification: 'Only editors archive posts.' } });
                await push('Archive');
                await find({ text: 'Only editors archive posts.' });
                expect(visits).toEqual([]);
            });

            it('is worded by the state of the record', async () => {
                await onRow([feature], { feature: { label: 'Unfeature', badge: { label: '1' } } });
                expect(said(await get('button', /^Unfeature/))).toMatch(/^Unfeature ?1$/);
                await scene.clear();
                await onRow([{ ...feature, tooltip: 'Puts it first' }], { feature: { tooltip: 'It leads the page' } });
                await tabTo(await get('button', 'Feature'));
                expect(said(await get('tooltip'))).toBe('It leads the page');
            });

            it('sits in a menu, in sections headed by their labels, where a URL opens as a link', async () => {
                const group: ActionGroup = {
                    label: 'Tools',
                    group: [
                        archive,
                        { group: [review], label: 'Review' },
                        { group: [handOver], label: 'Staff' },
                        {
                            name: 'original',
                            label: 'Open original',
                            requiresConfirmation: false,
                            openUrlInNewTab: true,
                        },
                        edit,
                    ],
                };
                await onRow([group], {
                    archive: {},
                    publish: {},
                    original: { url: 'https://example.com/hello' },
                    edit: { disabled: true, tooltip: 'Locked.', url: '/admin/posts/1/edit' },
                });
                await push('Tools');
                expect(await items()).toEqual([
                    'Archive',
                    'Publish',
                    expect.stringMatching(/^Open original/),
                    expect.stringMatching(/^Edit/),
                ]);
                await find({ text: 'Review' });
                expect(screen.queryByText('Staff'), 'the record shows none of its actions').toBeNull();
                const original = await get('menuitem', 'Open original');
                expect(['href', 'target', 'rel'].map((name) => original.getAttribute(name))).toEqual([
                    'https://example.com/hello',
                    '_blank',
                    'noopener noreferrer',
                ]);
                const locked = await get('menuitem', /^Edit/);
                expect([locked.getAttribute('href'), locked.getAttribute('aria-disabled')]).toEqual([null, 'true']);
                await scene.audit();
                await scene.clear();
                await onRow([archive, { group: [review], label: 'Tools' }], { archive: {} });
                await get('button', 'Archive');
                expect(screen.queryByRole('button', { name: 'Tools' })).toBeNull();
            });

            it('names the record as it asks, and sends the version that the row showed', async () => {
                await onRow([{ ...review, requiresVersion: true }], { publish: { version: '"v3"' } });
                await push('Publish');
                const dialog = within(await get('alertdialog', 'Publish “Rust in production”'));
                const submit = dialog.getByRole('button', { name: 'Publish' });
                await waitFor(() => expect(document.activeElement).toBe(submit));
                expect(visits).toEqual([]);
                await click(submit);
                expect(ran()).toEqual(['/admin/posts/1/actions/publish']);
                expect(runs()[0].options.headers).toEqual({ 'If-Match': '"v3"' });
            });

            it('starts on Cancel as it asks to delete the record, by its title and in its own words', async () => {
                await onRow([destroy], { delete: {} });
                await pick('Delete');
                const dialog = await get('alertdialog', 'Delete “Rust in production”?');
                expect(said(dialog)).toContain("This can't be undone");
                const cancel = within(dialog).getByRole('button', { name: 'Cancel' });
                await waitFor(() => expect(document.activeElement).toBe(cancel));
                await scene.audit();
                await confirm(/^Delete/, 'Delete post');
                expect(ran()).toEqual(['/admin/posts/1/actions/delete']);
                await scene.clear();
                await onRow([{ ...destroy, label: 'Discard' }], { delete: {} });
                await pick('Discard');
                within(await get('alertdialog', 'Discard “Rust in production”')).getByRole('button', {
                    name: 'Discard',
                });
            });

            it("shows the outcome of an optimistic run at once, from the row's state or its own patch", async () => {
                const pending = { records: { data: records.map(({ id }) => ({ id, status: 'pending' })) } };
                const outcome = {
                    records: { data: records.map(({ id }) => ({ id, status: id === 1 ? 'approved' : 'pending' })) },
                };
                const optimistic = { status: 'approved' };
                await onRow([review], { publish: { optimistic } });
                await push('Publish');
                await confirm(/^Publish/, 'Publish');
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                expect(patched(pending)).toEqual(outcome);
                expect(patched({})).toBeUndefined();
                await scene.clear();
                await onRow([{ ...archive, optimistic }], { archive: {} });
                await push('Archive');
                expect(patched(pending)).toEqual(outcome);
            });

            it('keeps the cell of a column with HTML until the server answers an optimistic run', async () => {
                const unset = { searchable: false, sortable: false, toggleable: false };
                const body: Column = { component: 'TextColumn', name: 'body', label: 'Body', html: true, ...unset };
                const optimistic = { status: 'approved', body: 'As approved' };
                const columns = [...posts.table.columns, body];
                await index(
                    { columns, recordActions: [{ ...archive, optimistic }] },
                    { recordActions: { '1': { archive: {} } } },
                );
                await click(await trigger('Rust in production', 'Archive'));
                const row = { id: 1, status: 'pending', body: '<b>Hello</b>' };
                expect(patched({ records: { data: [row] } })).toEqual({
                    records: { data: [{ ...row, status: 'approved' }] },
                });
            });

            it("runs in a relation manager's table over the rows of that table alone", async () => {
                const optimistic = { status: 'approved' };
                const headerActions: Action[] = [{ ...edit, name: 'create', label: 'New review', icon: 'plus' }];
                const recordActions = [{ ...archive, optimistic }];
                const table = { ...posts.table, headerActions, recordActions };
                await scene.show({ resource: { ...posts, table }, records });
                await find({ role: 'button', name: 'New review' });
                await click(await trigger('Async traits', 'Archive'));
                expect(ran()).toEqual(['/admin/staff/1/relations/posts/2/actions/archive']);
                const rows = { data: records.map(({ id }) => ({ id, status: 'pending' })) };
                const managed = managerProp('posts');
                expect(patched({ [managed]: { can: {}, records: rows }, records: rows })).toEqual({
                    [managed]: {
                        can: {},
                        records: {
                            data: records.map(({ id }) => ({ id, status: id === 2 ? 'approved' : 'pending' })),
                        },
                    },
                });
                expect(patched({ records: rows })).toBeUndefined();
            });

            it("runs on the owner from a relation manager's header, beside the manager's own", async () => {
                const ask: Action = { ...handOver, name: 'remind', label: 'Remind the writer' };
                const attach: Action = { ...archive, name: 'sync', label: 'Sync the posts' };
                const write: Action = { ...archive, name: 'write-to', label: 'Write to' };
                const headerActions = [{ ...archive, name: 'pay', label: 'Pay' }, attach, write];
                const shown = { ...posts, table: { ...posts.table, headerActions: [...headerActions, ask] } };
                const headerActionStates = {
                    pay: {},
                    'write-to': { url: 'mailto:bao@theforge.dev' },
                    remind: { disabled: true },
                };
                const { manager } = listProps({ resource: shown, records });
                const page = { [managerProp('posts')]: { ...manager, headerActionStates } };
                await scene.show({ resource: shown, records, props: { page } });
                await push('Pay');
                await push('Sync the posts');
                expect(ran()).toEqual(['/admin/staff/1/actions/pay', '/admin/staff/1/relations/posts/actions/sync']);
                const managed = [managerProp('posts')];
                expect(runs().map(({ options }) => options.only)).toEqual([undefined, managed]);
                expect((await get('link', 'Write to')).getAttribute('href')).toBe('mailto:bao@theforge.dev');
                expect((await get('button', 'Remind the writer')).getAttribute('aria-disabled')).toBe('true');
            });

            it("runs in a dashboard's table, and reloads that widget and the navigation's badges alone", async () => {
                const recordActions = [archive, { ...publish, recordModal: true }];
                const table = { ...posts.table, recordActions };
                const shown = listProps({ resource: { ...posts, table }, records });
                await scene.show({
                    widgets: [{ name: 'latest-posts', component: 'TableWidget', heading: 'Latest posts', eager: true }],
                    data: { 'latest-posts': { ...shown.manager, recordUrls: {} } },
                });
                await click(await trigger('Async traits', 'Archive'));
                await push('Open actions for Async traits');
                await click(await get('menuitem', 'Publish'));
                await confirm('Publish the post?', 'Publish now');
                expect(reads.map(({ url, params }) => [url, params])).toEqual([
                    ['/admin/posts/2/action-modal', { action: 'publish' }],
                ]);
                expect(ran()).toEqual(['/admin/posts/2/actions/archive', '/admin/posts/2/actions/publish']);
                for (const { options } of runs()) {
                    expect(options.only).toEqual(['widget:latest-posts', 'navigationBadges']);
                }
            });

            it('stays on the page with the refusal in a toast when the server refuses an optimistic run', async () => {
                await onRow([archive], { archive: { optimistic: { status: 'archived' } } });
                await push('Archive');
                const { onHttpException } = runs()[0].options;
                const data = { props: { error: { status: 403, message: 'Only moderators archive.' } } };
                expect(onHttpException!({ status: 403, data, headers: {} } as never)).toBe(false);
                await find({ text: 'Only moderators archive.' });
                expect(
                    onHttpException!({ status: 401, data: '{}', headers: {} } as never),
                    'an ended session',
                ).toBeUndefined();
            });

            it('asks in a form what it needs, and before it drops what the user typed', async () => {
                await onRow([handOver], { 'hand-over': {} });
                await push('Change author');
                const dialog = within(await get('dialog', 'Hand the post over'));
                dialog.getByText('The new author can edit it.');
                dialog.getByRole('button', { name: 'Hand over' });
                await scene.audit();
                await type(await dialog.findByLabelText(/^Reason/), 'On leave');
                await click(dialog.getByRole('button', { name: 'Cancel' }));
                await get('alertdialog', 'Discard your changes?');
            });

            it('shows an icon beside the heading of a confirmation that sets one, and none for its trigger alone', async () => {
                const icons = async (more: Partial<Action>) => {
                    await scene.clear();
                    await onRow([{ ...review, icon: 'send', modalHeading: 'Publish it?', ...more }], { publish: {} });
                    await push('Publish');
                    const heading = within(await get('alertdialog', 'Publish it?')).getByRole('heading');
                    await settle();
                    return heading.parentElement!.querySelectorAll('svg').length;
                };
                expect([await icons({}), await icons({ modalIcon: 'send' })]).toEqual([0, 1]);
            });

            it("starts a modal's buttons with Cancel, ends them with its own, and folds into More what has no room", async () => {
                const preview: Action = { name: 'preview', label: 'Preview', requiresConfirmation: false };
                const buttons = async () => {
                    await scene.clear();
                    // A phone draws a card in place of the row.
                    await index(
                        { recordActions: [{ ...handOver, extraFooterActions: [preview] }] },
                        { recordActions: { '1': { 'hand-over': {} } } },
                        [],
                        records.slice(0, 1),
                    );
                    await push('Change author');
                    const dialog = within(await get('dialog', 'Hand the post over'));
                    return dialog.getAllByRole('button').filter((button) => !button.closest('[data-overflow]'));
                };
                const names = (shown: HTMLElement[]) =>
                    shown
                        .map((button) => button.getAttribute('aria-label') ?? said(button))
                        .filter((name) => name !== 'Close');
                // Room for two buttons and More.
                vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(160);
                vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
                    this: HTMLElement,
                ) {
                    return { width: this.hasAttribute('data-toolbar-more') ? 30 : 60 } as DOMRect;
                });
                expect(names(await buttons())).toEqual(['Cancel', 'More', 'Hand over']);
                // The page behind has a More of its own.
                await click(within(await get('dialog')).getByRole('button', { name: 'More' }));
                expect(await items()).toEqual(['Preview']);
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                expect(names(await buttons()), 'a sheet stacks them').toEqual(['Cancel', 'Preview', 'Hand over']);
            });

            it('runs from the joined buttons of a group, which open no menu', async () => {
                await onRow([{ group: [archive, feature], buttonGroup: true }], { archive: {}, feature: {} });
                const group = (await get('button', 'Feature')).closest<HTMLElement>('[role="group"]')!;
                await click(within(group).getByRole('button', { name: 'Archive' }));
                expect(ran()).toEqual(['/admin/posts/1/actions/archive']);
                expect(screen.queryByRole('menu')).toBeNull();
                await scene.audit();
            });

            it('is named by its label where its icon stands alone, which its tooltip says', async () => {
                await onRow([{ ...archive, view: 'iconButton', icon: 'archive' }], { archive: {} });
                const trigger = await get('button', 'Archive');
                expect(said(trigger)).toBe('');
                await tabTo(trigger);
                expect(said(await get('tooltip'))).toBe('Archive');
            });

            it("shows the footer actions as the record's modal gives them", async () => {
                answer({
                    footerActions: {
                        schedule: { disabled: true, tooltip: 'Only editors schedule posts.' },
                        feature: { authorizationNotification: 'Only editors feature posts.' },
                    },
                });
                // A phone's sheet stacks its buttons, so none is folded away.
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                const footer = (name: string, label: string) => ({ name, label, requiresConfirmation: false });
                const extraFooterActions = [
                    footer('schedule', 'Schedule instead'),
                    footer('feature', 'Feature instead'),
                    footer('preview', 'Preview'),
                ];
                await index(
                    { recordActions: [{ ...handOver, recordModal: true, extraFooterActions }] },
                    { recordActions: { '1': { 'hand-over': {} }, '2': {}, '3': {} } },
                );
                await push('Change author');
                const dialog = within(await get('dialog', 'Hand the post over'));
                await waitFor(() => expect(dialog.queryByRole('button', { name: 'Preview' })).toBeNull());
                const disabled = dialog.getByRole('button', { name: 'Schedule instead' });
                expect(disabled.getAttribute('aria-disabled')).toBe('true');
                expect(described(disabled)).toBe('Only editors schedule posts.');
                await click(dialog.getByRole('button', { name: 'Feature instead' }));
                await find({ text: 'Only editors feature posts.' });
                expect(reads).toHaveLength(1);
            });

            it("opens the record's view in a modal, under its own heading where it has one", async () => {
                const form = { columns: {}, components: [{ component: 'TextInput', name: 'title', label: 'Title' }] };
                answer({ resource: { ...posts, form }, record: records[0], optionLabels: {}, entryUrls: {} });
                const view: Action = { name: 'view', label: 'View', requiresConfirmation: false, inModal: true };
                const states = { view: { url: '/admin/posts/1' } };
                await onRow([{ ...view, view: 'button' }], states);
                await pick('View');
                const dialog = await get('dialog', 'View Rust in production');
                await within(dialog).findByText('Title');
                expect(reads.map(({ method, url }) => [method, url])).toEqual([['get', '/admin/posts/1/record-view']]);
                await scene.audit();
                await scene.clear();
                const own = { modalHeading: 'The post', modalDescription: 'As readers see it.' };
                await onRow([{ ...view, ...own, label: 'Look inside' }], states);
                await pick('Look inside');
                expect(said(await get('dialog', 'The post'))).toContain('As readers see it.');
            });

            it('shows its fields and buttons while the record loads, then focuses the first empty field', async () => {
                const held = holds();
                const field = (name: string, label: string) => ({
                    component: 'TextInput',
                    name,
                    label,
                    required: false,
                });
                const schema = [field('title', 'Title'), field('note', 'Note')] as Action['schema'];
                await onRow([{ ...schedule, modalHeading: undefined, schema }], { schedule: {} });
                await push('Schedule');
                const dialog = within(await get('dialog', 'Schedule “Rust in production”'));
                await dialog.findByText('Title');
                dialog.getByText('Loading Schedule “Rust in production”…');
                expect(dialog.queryByRole('textbox')).toBeNull();
                expect(dialog.getByRole('button', { name: 'Schedule' })).toHaveProperty('disabled', true);
                expect(dialog.getByRole('button', { name: 'Cancel' })).toHaveProperty('disabled', false);
                await waitFor(() => expect(document.activeElement).toBe(dialog.getByRole('heading')));
                await held[0].answer({ fill: { title: 'Rust night', note: null } });
                const note = await dialog.findByRole('textbox', { name: 'Note' });
                await waitFor(() => expect(document.activeElement).toBe(note));
                expect(dialog.getByRole('textbox', { name: 'Title' })).toHaveProperty('value', 'Rust night');
                expect(dialog.getByRole('button', { name: 'Schedule' })).toHaveProperty('disabled', false);
            });

            it("shows the text of the record's values that fill it, whatever its entries render", async () => {
                answer({ fill: { note: '<b>For Friday</b>' } });
                const field = { component: 'TextInput', name: 'note', label: 'Note', required: false };
                const entry = { component: 'TextEntry', name: 'note', label: 'As stored', html: true };
                const schema = [field, entry] as Action['schema'];
                await onRow([{ ...schedule, schema }], { schedule: {} });
                await push('Schedule');
                const stored = await get('group', 'As stored');
                await waitFor(() => expect(said(stored)).toContain('<b>For Friday</b>'));
                expect(stored.querySelector('b')).toBeNull();
            });

            it('goes on from its heading once the record has loaded, after a modal that read none', async () => {
                const held = holds();
                const field = (name: string, label: string) => ({
                    component: 'TextInput',
                    name,
                    label,
                    required: false,
                });
                const schema = [field('title', 'Title'), field('note', 'Note')] as Action['schema'];
                const extraFooterActions = [{ ...archive, name: 'preview', label: 'Preview' }];
                await onRow(
                    [
                        handOver,
                        { ...schedule, modalHeading: undefined, schema },
                        { ...review, recordModal: true, extraFooterActions },
                    ],
                    { 'hand-over': {}, schedule: {}, publish: {} },
                );
                const focuses = (dialog: HTMLElement, role: string, name: string) =>
                    waitFor(() => expect(document.activeElement).toBe(within(dialog).getByRole(role, { name })));
                const cancels = async (dialog: HTMLElement) => {
                    await click(within(dialog).getByRole('button', { name: 'Cancel' }));
                    await waitFor(() => expect(dialog.isConnected).toBe(false));
                };
                await push('Change author');
                await cancels(await get('dialog', 'Hand the post over'));

                await pick('Schedule');
                const form = await get('dialog', 'Schedule “Rust in production”');
                await focuses(form, 'heading', 'Schedule “Rust in production”');
                await held[0].answer({ fill: { title: 'Rust night', note: null } });
                await focuses(form, 'textbox', 'Note');
                await cancels(form);

                await pick('Publish');
                const confirmation = await get('dialog', 'Publish “Rust in production”');
                await focuses(confirmation, 'heading', 'Publish “Rust in production”');
                await held[1].answer({});
                await focuses(confirmation, 'button', 'Publish');
            });

            it("is described by the record's own words once they arrive, or by its heading without any", async () => {
                const held = holds();
                const asking = [{ ...review, recordModal: true }];
                await onRow(asking, { publish: {} });
                await push('Publish');
                const dialog = await get('alertdialog', 'Publish “Rust in production”');
                await held[0].answer({ description: 'Readers get an email.' });
                await waitFor(() => expect(described(dialog)).toBe('Readers get an email.'));
                await scene.clear();
                await onRow(asking, { publish: {} });
                await push('Publish');
                const bare = await get('alertdialog', 'Publish “Rust in production”');
                await held[1].answer({});
                await waitFor(() => expect(described(bare)).toBe('Publish “Rust in production”'));
            });

            it('waits for the selection that it reads, and posts it as its input', async () => {
                const copy: Action = { ...archive, name: 'copy', label: 'Copy', selectedRecordsField: 'posts' };
                const toolbarActions = [{ ...archive, name: 'archive-all', label: 'Archive all' }];
                await index({ recordActions: [copy], toolbarActions }, { recordActions: { '1': { copy: {} } } });
                expect((await get('button', 'Copy')).getAttribute('aria-disabled')).toBe('true');
                for (const title of ['Async traits', 'Zero-cost futures']) {
                    await click(within(await row(title)).getByRole('checkbox'));
                }
                await push('Copy');
                expect(runs().map(({ path, data }) => [path, data])).toEqual([
                    ['/admin/posts/1/actions/copy', { posts: ['2', '3'] }],
                ]);
            });

            describe("from the page's address", () => {
                it('shows a refusal, and no modal, when the server denies it', async () => {
                    address('/admin/posts?action=publish&record=12');
                    answers(() => Promise.reject(new Error('403')));
                    await index({ recordActions: [review] });
                    await waitFor(() => expect(screen.getAllByRole('alert').map(said).join()).not.toBe(''));
                    expect(screen.queryByRole('alertdialog')).toBeNull();
                });

                it('asks before it runs one without a modal, with the version that the link carries', async () => {
                    address('/admin/posts?page=2&action=archive&record=12&version=%22v3%22');
                    await index({ recordActions: [archive] });
                    const dialog = within(await get('alertdialog'));
                    expect(vi.mocked(router.replace).mock.calls.map(([page]) => page)).toContainEqual(
                        expect.objectContaining({ url: '/admin/posts?page=2' }),
                    );
                    expect(runs()).toEqual([]);
                    await click(dialog.getByRole('button', { name: 'Archive' }));
                    expect(ran()).toEqual(['/admin/posts/12/actions/archive']);
                    expect(runs()[0].options.headers).toEqual({ 'If-Match': '"v3"' });
                });

                it('is left alone where the link is for another part of the page', async () => {
                    for (const link of ['?action=publish', '?action=feature&record=12']) {
                        address(`/admin/posts${link}`);
                        await index({ recordActions: [review] });
                        await row('Rust in production');
                        expect(screen.queryByRole('alertdialog')).toBeNull();
                        await scene.clear();
                    }
                    expect(reads).toEqual([]);
                });
            });
        });

        describe("in a page's header", () => {
            const simple = (name: string, label: string, more: Partial<Action> = {}): Action => ({
                name,
                label,
                requiresConfirmation: false,
                ...more,
            });
            const view = (headerActions: ActionItem[], actionStates: States) =>
                scene.show({
                    resourcePage: 'view',
                    resource: { ...posts, infolist: { columns: {}, components: [] } } as unknown as Resource,
                    record: records[0],
                    headerActions,
                    props: { page: { actionStates } },
                });
            const bar = async () => within(await get('group', 'Page actions'));
            const phone = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
            // What the user reaches in the header, in its order, once the row knows what it has the room for.
            const shows = (...names: string[]) =>
                waitFor(async () => {
                    const row = await get('group', 'Page actions');
                    const reached = [...row.querySelectorAll<HTMLElement>('button, a')].filter(
                        (control) => !control.closest('[data-overflow]'),
                    );
                    expect(reached.map((control) => control.ariaLabel ?? said(control))).toEqual(names);
                });
            const color = (control: HTMLElement) => control.dataset.halogenColor;
            const archive = simple('archive', 'Archive', { color: 'warning', outlined: true });
            const lead = simple('publish', 'Publish', { color: 'success' });
            const remove = simple('delete', 'Delete', { color: 'danger', requiresConfirmation: true });
            const edit = simple('edit', 'Edit');
            const states = { publish: {}, archive: {}, delete: {}, edit: { url: '/admin/posts/1/edit' } };
            const editing = (resource: Partial<Resource>) =>
                scene.show({
                    resourcePage: 'edit',
                    resource: { ...posts, ...resource },
                    record: records[0],
                    headerActions: [lead, archive, remove],
                    props: { page: { actionStates: states } },
                });

            it("ends with the main one, which is Edit's place until the page declares its own, and deletes from More", async () => {
                await view([remove, archive, edit], states);
                await shows('Archive', 'More', 'Edit');
                await scene.clear();
                await view([lead, remove, archive, edit], states);
                await shows('Archive', 'Edit', 'More', 'Publish');
                expect([color(await get('button', 'Publish')), color(await get('button', 'Archive'))]).toEqual([
                    'primary',
                    undefined,
                ]);
                await push('More');
                expect(await items()).toEqual(['Delete']);
                await scene.clear();
                await editing({});
                await shows('Archive', 'More', 'Publish');
                expect(color(await get('button', 'Publish')), "the form's Save is the main one").toBeUndefined();
            });

            it("ends a list's header with New, whose colour no other action takes", async () => {
                for (const narrow of [false, true]) {
                    if (narrow) phone();
                    await index({}, { actionStates: { sync: {} } }, [{ ...sync, color: 'primary' }]);
                    await shows('Sync feeds', 'New post');
                    expect((await get('button', 'Sync feeds')).dataset.halogenButton).toBe('outline');
                    await scene.clear();
                }
            });

            it('runs under the resource, and hides where the user may not run it', async () => {
                await index({}, { actionStates: { sync: {} } }, [
                    sync,
                    simple('import', 'Import', { resourceAction: true }),
                ]);
                await push('Sync feeds');
                expect(ran()).toEqual(['/admin/posts/actions/sync']);
                expect(screen.queryByRole('button', { name: 'Import' })).toBeNull();
                await scene.clear();
                await view([sync], { sync: {} });
                await push('Sync feeds');
                expect(ran(), "a record's page has it too").toEqual(Array(2).fill('/admin/posts/actions/sync'));
            });

            it("asks first where the page's address names it, in the header or the list's toolbar", async () => {
                const actionStates = { sync: {} };
                const asked: string[] = [];
                for (const [toolbarActions, headerActions] of [
                    [[], [sync]],
                    [[sync], []],
                ]) {
                    address('/admin/posts?action=sync');
                    await index({ toolbarActions }, { actionStates }, headerActions);
                    const dialog = within(await get('alertdialog', 'Sync feeds'));
                    expect(ran()).toEqual(asked);
                    await click(dialog.getByRole('button', { name: 'Sync feeds' }));
                    asked.push('/admin/posts/actions/sync');
                    expect(ran()).toEqual(asked);
                    await scene.clear();
                }
            });

            it("runs beside the list's deferred props, and after a visit in flight", async () => {
                await index({}, {}, [sync]);
                const send = (name: string, visit: object) =>
                    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit } }));
                const deferred = { method: 'get', async: true, only: ['tabCounts'] };
                const visit = { method: 'get' };
                send('start', deferred);
                send('start', visit);
                try {
                    await push('Sync feeds');
                    expect(runs()).toEqual([]);
                } finally {
                    send('finish', visit);
                }
                await waitFor(() => expect(ran()).toEqual(['/admin/posts/actions/sync']));
                send('finish', deferred);
            });

            it("exports the checked columns of every record that the list's query selects", async () => {
                await index({ exporter }, narrowed, [{ ...exporting, resourceAction: true }]);
                await push('Export');
                const dialog = within(await get('dialog', 'Export posts'));
                const [title, , time] = ['Title', 'Author', 'Reading time'].map((name) =>
                    dialog.getByRole('checkbox', { name }),
                );
                expect(time.getAttribute('aria-checked')).toBe('false');
                await click(time);
                await click(title);
                await click(dialog.getByRole('radio', { name: 'Excel (XLSX)' }));
                await scene.audit();
                await click(dialog.getByRole('button', { name: 'Export' }));
                expect(runs().map(({ path, data }) => [path, data])).toEqual([
                    [
                        '/admin/posts/exports',
                        { query: 'search=rust&sort=-title', columns: ['user__name', 'reading_time'], format: 'xlsx' },
                    ],
                ]);
            });

            it("sends the export's options, and shows the error of one under its field", async () => {
                const options = [{ component: 'TextInput', name: 'campaign', label: 'Campaign', required: false }];
                await index({ exporter: { ...exporter, options } as typeof exporter }, narrowed, [
                    { ...exporting, resourceAction: true },
                ]);
                await push('Export');
                const dialog = within(await get('dialog', 'Export posts'));
                await type(await dialog.findByLabelText('Campaign'), 'spring');
                await click(dialog.getByRole('button', { name: 'Export' }));
                expect(runs()[0].data).toMatchObject({ options: { campaign: 'spring' } });
                await runs()[0].options.onError!({ 'options.campaign': 'The campaign is over.' }, {} as never);
                await dialog.findByText('The campaign is over.');
            });

            it("names the choices that the export's options start with", async () => {
                const options = [
                    { component: 'Select', name: 'month', label: 'Month', searchResults: true, default: '2026-12' },
                ];
                const choosing = {
                    ...exporter,
                    options,
                    optionLabels: { month: 'December' },
                } as unknown as typeof exporter;
                await index({ exporter: choosing }, narrowed, [{ ...exporting, resourceAction: true }]);
                await push('Export');
                const dialog = within(await get('dialog', 'Export posts'));
                const month = await dialog.findByRole<HTMLInputElement>('combobox', { name: 'Month' });
                await waitFor(() => expect(month.value).toBe('December'));
                await scene.audit();
            });

            describe('imports a file, and', () => {
                const importing = simple('import', 'Import', { resourceAction: true });
                const importer = {
                    maxRows: 10_000,
                    columns: [
                        { name: 'title', label: 'Title', requiredMapping: true, example: 'Rust in production' },
                        { name: 'published_at', label: 'First published' },
                    ],
                };
                const csv = (text: string) => new File([text], 'posts.csv', { type: 'text/csv' });
                const open = async (more: object = {}) => {
                    const table = { importer: { ...importer, ...more } } as unknown as Partial<Resource['table']>;
                    await index(table, { actionStates: { import: {} } }, [importing]);
                    await push('Import');
                    return within(await get('dialog', 'Import posts'));
                };

                it('lists the columns that it may hold until the user chooses it', async () => {
                    const dialog = await open();
                    const browse = dialog.getByRole('button', { name: 'File: browse' });
                    expect(described(browse)).toBe('CSV or Excel (.xlsx), up to 10,000 rows');
                    const columns = within(dialog.getByRole('group', { name: 'Columns that the file holds' }));
                    expect(columns.getAllByRole('term').map(said)).toEqual(['Title', 'First published']);
                    expect(columns.getAllByRole('definition').map(said)).toEqual([
                        'Required · for example Rust in production',
                        'Optional',
                    ]);
                    await scene.audit();
                    await chooseFiles(csv('title\nHello\n'));
                    await dialog.findByText('posts.csv');
                    expect(dialog.queryByRole('group', { name: 'Columns that the file holds' })).toBeNull();
                });

                it('fills each column from the header that names it, or from the one that the user picks', async () => {
                    const dialog = await open();
                    const file = csv('title,Went live\nHello,2026-12-01\n');
                    await chooseFiles(file);
                    expect(said(await dialog.findByRole('combobox', { name: /^Title/ }))).toBe('title');
                    await scene.audit();
                    await choose('First published', 'Went live');
                    await click(dialog.getByRole('button', { name: 'Import' }));
                    const [run] = runs();
                    expect(run.path).toBe('/admin/posts/imports');
                    expect(run.data).toEqual({ file, mapping: { title: 'title', published_at: 'Went live' } });
                    await run.options.onError!({ 'mapping.title': 'The title is too long.' }, {} as never);
                    await dialog.findByText('The title is too long.');
                });

                it('names the choices that its options start with', async () => {
                    const options = [
                        { component: 'Select', name: 'month', label: 'Month', searchResults: true, default: '2026-12' },
                    ];
                    const dialog = await open({ options, optionLabels: { month: 'December' } });
                    const month = await dialog.findByRole<HTMLInputElement>('combobox', { name: 'Month' });
                    await waitFor(() => expect(month.value).toBe('December'));
                });

                it('sends its options as JSON beside it', async () => {
                    const options = [
                        { component: 'Toggle', name: 'send_confirmation', label: 'Send the email', required: false },
                    ];
                    const dialog = await open({ options });
                    await click(await dialog.findByRole('switch', { name: 'Send the email' }));
                    await chooseFiles(csv('title\nHello\n'));
                    await dialog.findByText('posts.csv');
                    await click(dialog.getByRole('button', { name: 'Import' }));
                    expect(runs()[0].data).toMatchObject({ options: '{"send_confirmation":true}' });
                });
            });

            it('folds the default group into one More menu before the destructive ones, and keeps a labelled one', async () => {
                const group = [simple('feature', 'Feature')];
                const tools = { label: 'Tools', group: [simple('pin', 'Pin')] };
                await view([archive, { group }, tools, remove], { archive: {}, feature: {}, pin: {}, delete: {} });
                const row = await bar();
                expect(row.getAllByRole('button').map((button) => said(button) || button.ariaLabel)).toEqual(
                    expect.arrayContaining(['Archive', 'Tools', 'More']),
                );
                expect(row.queryByRole('button', { name: 'Open actions' })).toBeNull();
                expect(row.queryByRole('button', { name: 'Delete' })).toBeNull();
                await click(row.getByRole('button', { name: 'More' }));
                expect(await items()).toEqual(['Feature', 'Delete']);
                await scene.audit();
            });

            it("leaves one action beside the menu of the others on a phone's record page", async () => {
                phone();
                await view([lead, archive, edit], states);
                const row = await bar();
                row.getByRole('button', { name: 'Publish' });
                await click(row.getByRole('button', { name: 'More' }));
                expect(await items()).toEqual(['Archive', 'Edit']);
                await scene.clear();
                await view([archive], states);
                await shows('Archive');
            });

            it("folds into the menu of the form's bar on a phone, whose Save is the main one", async () => {
                phone();
                await editing({ formActionsAreSticky: true });
                const saves = (await get('button', /^Save/)).closest<HTMLElement>('[data-sticky-action-bar]')!;
                await click(within(saves).getByRole('button', { name: 'More' }));
                expect(await items()).toEqual(['Publish', 'Archive', 'Delete']);
                await scene.clear();
                const headerActions = [sync, simple('purge', 'Purge the cache')];
                const form = { columns: {}, components: [{ component: 'TextInput', name: 'name', label: 'Name' }] };
                await scene.show({
                    component: 'Halogen/Pages/Show',
                    address: '/admin/settings',
                    props: {
                        page: {
                            page: { slug: 'settings', title: 'Settings', submit: true, form, headerActions },
                            record: { name: 'The Forge' },
                            fileUrls: {},
                            downloadUrls: {},
                            entryUrls: {},
                            formActions: {},
                            actionStates: { sync: {}, purge: {} },
                            isProfile: false,
                            headerWidgets: [],
                            footerWidgets: [],
                        },
                    },
                });
                const saving = (await get('button', /^Save/)).closest<HTMLElement>('[data-sticky-action-bar]')!;
                await click(await within(saving).findByRole('button', { name: 'More' }));
                expect(await items()).toEqual(['Sync feeds', 'Purge the cache']);
            });

            it('counts what waits for it once the page has the count', async () => {
                const pending = simple('pending', 'Pending', { countBadge: true });
                const queue = { label: 'Queue', group: [{ ...pending, name: 'spam', label: 'Spam' }] };
                const actionBadges = { pending: { label: '40', color: 'warning' }, spam: { label: '7' } };
                await view([pending, queue], { pending: {}, spam: {} });
                expect(said(await get('button', /^Pending/))).toBe('Pending');
                await scene.clear();
                await scene.show({
                    resourcePage: 'view',
                    resource: posts,
                    record: records[0],
                    headerActions: [pending, queue],
                    props: { page: { actionBadges } },
                });
                expect(said(await get('button', /^Pending/))).toMatch(/^Pending ?40$/);
                await push('Queue');
                expect(said(await get('menuitem', /^Spam/))).toMatch(/^Spam ?7$/);
            });
        });

        describe("in a record page's header", () => {
            const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };
            const open: Action = { name: 'open', label: 'Open the original', requiresConfirmation: false };
            const remove: Action = { name: 'delete', label: 'Delete', color: 'danger', requiresConfirmation: true };

            it("runs on the record at its resource's address, and asks in the record's words", async () => {
                await scene.show({
                    component: 'Halogen/Pages/Show',
                    address: '/admin/posts/a%2Fb/seo',
                    props: {
                        page: {
                            page: {
                                v: 1,
                                slug: 'posts/a%2Fb/seo',
                                title: 'SEO preview',
                                submit: false,
                                form: { columns: {}, components: [] },
                                headerActions: [archive, open, remove],
                            },
                            actionStates: {
                                archive: {},
                                open: { url: 'https://partner.example/a' },
                                delete: { version: '"3"' },
                            },
                            actionRecord: { resource: 'posts', key: 'a/b', title: 'Async traits', modelLabel: 'post' },
                            fileUrls: {},
                            downloadUrls: {},
                            entryUrls: {},
                            formActions: {},
                            isProfile: false,
                            headerWidgets: [],
                            footerWidgets: [],
                        },
                    },
                });
                await push('Archive');
                expect(ran()).toEqual(['/admin/posts/a%2Fb/actions/archive']);
                expect((await get('link', 'Open the original')).getAttribute('href')).toBe('https://partner.example/a');
                await push('More');
                await click(await get('menuitem', 'Delete'));
                await confirm('Delete “Async traits”?', 'Delete post');
                expect(ran().at(-1)).toBe('/admin/posts/a%2Fb/actions/delete');
            });
        });

        describe("in a page's header, which has no resource", () => {
            const share: Action = { name: 'share', label: 'Share the calendar', requiresConfirmation: false };
            const purge: Action = { name: 'purge', label: 'Purge the cache', requiresConfirmation: false };
            const why = 'Only editors change the settings.';
            const calendar = { v: 1, title: 'Calendar', url: '/admin/calendar', columns: { default: 1 } } as const;
            const page = (actionStates: States) =>
                scene.show({
                    dashboard: { ...calendar, widgets: [], headerActions: [share, purge] },
                    data: {},
                    props: { page: { actionStates } },
                });

            it("runs at the page's own address", async () => {
                await page({ share: {}, purge: {} });
                await push('Share the calendar');
                expect(ran()).toEqual(['/admin/calendar/actions/share']);
            });

            it('says why it is disabled, or that the policy denies it, and hides without a state', async () => {
                await page({ purge: { disabled: true, tooltip: why } });
                expect(screen.queryByRole('button', { name: 'Share the calendar' })).toBeNull();
                const trigger = await get('button', 'Purge the cache');
                expect([trigger.getAttribute('aria-disabled'), described(trigger)]).toEqual(['true', why]);
                await click(trigger);
                await scene.clear();
                await page({ purge: { authorizationNotification: why } });
                await push('Purge the cache');
                await find({ text: why });
                expect(runs()).toEqual([]);
            });

            it("asks first where the page's address names it, unless the user may not run it", async () => {
                for (const states of [{}, { purge: { disabled: true } }] as States[]) {
                    address('/admin/calendar?month=2026-12&action=purge');
                    await page(states);
                    await settle();
                    expect(screen.queryByRole('alertdialog')).toBeNull();
                    await scene.clear();
                }
                await page({ purge: {} });
                await confirm('Purge the cache', 'Purge the cache');
                expect(ran()).toEqual(['/admin/calendar/actions/purge']);
            });
        });

        describe('that requires a confirmation', () => {
            const url = '/admin/confirm-password';
            const panel = { passwordConfirmationUrl: url };
            const app = { id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } };
            const riddle = { id: 'riddle', label: 'Riddle', input: { type: 'code', length: 4 } };
            const offer = {
                url,
                providers: [app, riddle],
                provider: 'app',
                resendUrl: null,
                cancelUrl: '/admin',
                hasPassword: true,
                hasRecovery: true,
            };
            // What the server says of the user, whose right code is 123456.
            const member = (state: { confirmed: boolean }, right: (answer: unknown) => unknown = (answer) => answer) =>
                answers(({ method, url: asked, params, data }) => {
                    if (asked === `${url}/status`) return state;
                    if (method === 'get') return { ...offer, provider: (params?.provider as string) ?? 'app' };
                    const given = JSON.parse(String(data)) as Record<string, string>;
                    if (asked === url && given.provider === 'app' && given.code === '123456') return right(reply(201));
                    const errors =
                        given.recovery_code === undefined
                            ? { code: ['Wrong or expired code. Try again.'] }
                            : { recovery_code: ['Wrong or used code. Try another one.'] };
                    const body = { message: 'Wrong code', errors };
                    const response = { status: 422, data: JSON.stringify(body), headers: {} };
                    return Promise.reject(new HttpResponseError('Wrong code', response));
                });
            const feature: Action = { ...(header.actions[0] as Action), requiresPasswordConfirmation: true };
            const page = async (drawn: ActionScene | ListScene) => {
                const props = { ...drawn.props, page: { ...drawn.props?.page, panel } };
                const shown = { ...drawn, props } as ActionScene;
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: scenePage(shown) } }));
                await scene.show(shown);
            };
            const form = async () => within(await get('dialog', 'Feature the post'));
            const title = message({ message: 'auth.password_confirmation.title' });
            const asks = () => get('dialog', title);
            const code = () => labelled(message({ message: 'auth.multi_factor.code' }));
            // The field sends the code with its last digit.
            const answered = async (value: string) => type(await code(), value);
            const send = async () => {
                await type((await form()).getByRole('textbox', { name: 'Note' }), 'Lead story');
                const button = (await form()).getByRole('button', { name: 'Feature on the front page' });
                await focus(button);
                await click(button);
                return button;
            };
            const sent = () => runs().map(({ path, data }) => [path, data]);
            const lead = ['/admin/posts/1/actions/feature', { note: 'Lead story' }];

            let unfollow: () => void;
            beforeEach(() => void (unfollow = followPage()));
            afterEach(() => unfollow());

            it('runs with no question for a user who confirmed lately', async () => {
                member({ confirmed: true });
                await page({ ...header, actions: [feature] });
                await send();
                await waitFor(() => expect(sent()).toEqual([lead]));
                expect(reads.map((read) => read.url)).toEqual([`${url}/status`]);
                expect(screen.queryByRole('dialog', { name: title })).toBeNull();
            });

            it('asks over its modal, and then runs once with what the user typed', async () => {
                member({ confirmed: false });
                await page({ ...header, actions: [feature] });
                const button = await send();
                fireEvent.click(button);
                await waitFor(async () => expect(document.activeElement).toBe(await code()));
                expect(described(await asks())).toBe('Enter the code from your authenticator app');
                await scene.audit();
                await answered('123456');
                await waitFor(() => expect(sent()).toEqual([lead]));
                expect(reads.filter((read) => read.url === `${url}/status`)).toHaveLength(1);
                await waitFor(() => expect(screen.queryByRole('dialog', { name: title })).toBeNull());
            });

            it('tells a wrong answer where the user typed it, and runs nothing', async () => {
                member({ confirmed: false });
                await page({ ...header, actions: [feature] });
                await send();
                await answered('000000');
                await find({ text: 'Wrong or expired code. Try again.' });
                await waitFor(async () => expect(document.activeElement).toBe(await code()));
                expect(sent()).toEqual([]);
                await answered('123456');
                await waitFor(() => expect(sent()).toEqual([lead]));
            });

            it('leaves its modal as it was when the user closes the question', async () => {
                member({ confirmed: false });
                await page({ ...header, actions: [feature] });
                const button = await send();
                const question = await asks();
                await press(await code(), 'Escape');
                await waitFor(() => expect(question.isConnected).toBe(false));
                expect((await form()).getByRole('textbox', { name: 'Note' })).toHaveProperty('value', 'Lead story');
                await waitFor(() => expect(document.activeElement).toBe(button));
                expect(sent()).toEqual([]);
                await click(button);
                await answered('123456');
                await waitFor(() => expect(sent()).toEqual([lead]));
            });

            it("offers the user's other ways to confirm without leaving the page", async () => {
                member({ confirmed: false });
                await page({ ...header, actions: [feature] });
                await send();
                await click(within(await asks()).getByRole('button', { name: 'Riddle' }));
                await waitFor(async () => expect((await code()).maxLength).toBe(4));
                expect(reads.at(-1)?.params).toEqual({ provider: 'riddle' });
                const recovery = message({ message: 'auth.multi_factor.challenge.use_recovery_code' });
                await click(within(await asks()).getByRole('button', { name: recovery }));
                await labelled(message({ message: 'auth.multi_factor.recovery_code' }));
                expect(visits).toEqual([]);
            });

            it('takes no right answer for a question that the user closed as one for the next', async () => {
                let arrive!: () => void;
                const late = new Promise<void>((resolve) => (arrive = resolve));
                member({ confirmed: false }, (answer) => late.then(() => answer));
                await page({ ...header, actions: [feature] });
                const button = await send();
                const question = await asks();
                await answered('123456');
                await press(question, 'Escape');
                await waitFor(() => expect(question.isConnected).toBe(false));
                await click(button);
                await asks();
                arrive();
                await settle();
                expect(sent()).toEqual([]);
                await asks();
            });

            it("takes nothing but the server's 201 for a right answer", async () => {
                member({ confirmed: false }, () => reply(200, {}));
                await page({ ...header, actions: [feature] });
                await send();
                await answered('123456');
                await find({ text: { message: 'errors.error' } });
                await asks();
                expect(sent()).toEqual([]);
            });

            it('says that a recovery code is missing where the user types it', async () => {
                member({ confirmed: false });
                await page({ ...header, actions: [feature] });
                await send();
                const recovery = message({ message: 'auth.multi_factor.challenge.use_recovery_code' });
                await click(within(await asks()).getByRole('button', { name: recovery }));
                await labelled(message({ message: 'auth.multi_factor.recovery_code' }));
                const confirm = message({ message: 'auth.password_confirmation.action' });
                const buttons = within(await asks()).getAllByRole('button');
                const cancel = message({ message: 'actions.cancel' });
                expect(
                    buttons
                        .map((button) => button.textContent.trim())
                        .filter(Boolean)
                        .slice(-2),
                ).toEqual([cancel, confirm]);
                await click(within(await asks()).getByRole('button', { name: confirm }));
                await find({ text: 'Wrong or used code. Try another one.' });
                expect(sent()).toEqual([]);
            });

            it('asks before a run that has no modal', async () => {
                member({ confirmed: false });
                await page(list([{ ...feature, modalHeading: undefined, schema: undefined }]));
                await click(await trigger('Async traits', 'Feature'));
                await answered('123456');
                await waitFor(() => expect(sent()).toEqual([['/admin/posts/2/actions/feature', {}]]));
            });
        });

        describe('on the selection', () => {
            const publishing: Action = { name: 'publish', label: 'Publish selected', requiresConfirmation: false };
            const bar = async () => within(await get('region', 'Selected posts'));
            const select = async (...titles: string[]) => {
                for (const title of titles) await click(within(await row(title)).getByRole('checkbox'));
            };
            const every = async () => {
                await click(await get('checkbox', 'Select page'));
                await push(/^Select all/);
            };
            const paged = { paginator: { total: 40, last_page: 4 } };
            const bulk = (
                action: Partial<Action>,
                page: Record<string, unknown> = {},
                resource: Partial<Resource> = {},
            ) =>
                scene.show({
                    resourcePage: 'index',
                    resource: {
                        ...posts,
                        ...resource,
                        table: { ...posts.table, toolbarActions: [{ ...publishing, ...action }] },
                    },
                    records,
                    headerActions: [],
                    props: { ...paged, page } as never,
                });

            it('shows each action of the bar, those of a group too, the destructive last before a menu of the rest', async () => {
                const actions = ['Delete', 'Approve', 'Mark as spam', 'Archive'].map((label) => ({
                    ...publishing,
                    name: label.toLowerCase(),
                    label,
                }));
                const [first, ...others] = actions;
                await index({ toolbarActions: [first, { group: others, label: 'Moderation' }] });
                await select('Rust in production', 'Async traits');
                (await bar()).getByText('2 selected');
                const group = within((await bar()).getByRole('group', { name: 'Bulk actions' }));
                expect(group.getAllByRole('button').map((button) => said(button) || button.ariaLabel)).toEqual([
                    'Approve',
                    'Mark as spam',
                    'Archive',
                    'Delete',
                    'More',
                ]);
            });

            it('runs under the lens that the list shows', async () => {
                await bulk({}, {}, { lens: 'top-posts' });
                await select('Rust in production');
                await click((await bar()).getByRole('button', { name: 'Publish selected' }));
                expect(runs().map(({ path, data }) => [path, data])).toEqual([
                    ['/admin/posts/lenses/top-posts/bulk-actions/publish', { keys: ['1'], input: {} }],
                ]);
            });

            it("exports the selected records under the list's lens", async () => {
                const table = { ...posts.table, exporter, toolbarActions: [exporting] };
                await scene.show({
                    resourcePage: 'index',
                    resource: { ...posts, lens: 'top-posts', table },
                    records,
                    headerActions: [],
                    props: { page: narrowed },
                });
                await select('Rust in production', 'Zero-cost futures');
                await click((await bar()).getByRole('button', { name: 'Export' }));
                const dialog = within(await get('dialog', 'Export posts'));
                dialog.getByText('2 records');
                await click(dialog.getByRole('button', { name: 'Export' }));
                const query = 'search=rust&sort=-title';
                expect(runs().map(({ path, data }) => [path, data])).toEqual([
                    [
                        '/admin/posts/lenses/top-posts/exports',
                        { query, columns: ['title', 'user__name'], format: 'csv', keys: ['1', '3'] },
                    ],
                ]);
            });

            it("sends the versions of the rows, which every match can't", async () => {
                await bulk({ requiresVersion: true }, { recordVersions: { '1': '"v3"' } });
                await select('Rust in production', 'Zero-cost futures');
                await click((await bar()).getByRole('button', { name: 'Publish selected' }));
                expect(runs()[0].data).toEqual({ keys: ['1', '3'], versions: { '1': '"v3"' }, input: {} });
                await scene.clear();
                await bulk({ requiresVersion: true });
                await every();
                const button = (await bar()).getByRole('button', { name: 'Publish selected' });
                expect(button.getAttribute('aria-disabled')).toBe('true');
            });

            it('shows its patch at once over each selected row that allows it', async () => {
                const page = { records: { data: records.map(({ id }) => ({ id, status: 'pending' })) } };
                const statuses = () =>
                    (patched(page) as typeof page).records.data.map(({ id, status }) => `${id}:${status}`);
                const bulkActions: BulkActionNames = { '1': ['publish'], '2': ['publish'], '3': [] };
                const optimistic = { status: 'approved' };
                await bulk({ optimistic }, { bulkActions });
                await select('Rust in production');
                await click((await bar()).getByRole('button', { name: 'Publish selected' }));
                expect(statuses()).toEqual(['1:approved', '2:pending', '3:pending']);
                await scene.clear();
                await bulk({ optimistic }, { bulkActions });
                await every();
                await click((await bar()).getByRole('button', { name: 'Publish selected' }));
                expect(statuses()).toEqual(['1:approved', '2:approved', '3:pending']);
            });

            it("opens on the records that the page's address names, and selects them", async () => {
                address('/admin/posts?tab=draft&action=publish&records[]=1&records[]=7&versions[1]=%22v3%22');
                await bulk({ requiresVersion: true });
                const dialog = within(await get('alertdialog', 'Publish selected (2 posts)'));
                await find({ text: '2 selected' });
                expect(runs()).toEqual([]);
                await click(dialog.getByRole('button', { name: 'Publish selected' }));
                expect(runs().map(({ path, data }) => [path, data])).toEqual([
                    ['/admin/posts/bulk-actions/publish', { keys: ['1', '7'], versions: { '1': '"v3"' }, input: {} }],
                ]);
            });
        });
    });
}
