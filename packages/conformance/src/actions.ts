import type { Action, ActionModal } from '@halogenhq/core';
import { http, type HttpClient, type HttpRequestConfig } from '@inertiajs/core';
import { fireEvent, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { find, message, recordVisits, stage } from './harness';
import { posts, records, row } from './posts';
import type { ActionScene, ListScene, Mount } from './scene';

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

// Chooses the action in the row's menu, whose button takes the focus back.
async function run(title: string, label: string): Promise<HTMLElement> {
    const name = message({ message: 'table.actions.open_for', replace: { title } });
    const menu = await within(await row(title)).findByRole('button', { name }, { timeout: 5000 });
    fireEvent.click(menu);
    const [item] = await find({ role: 'menuitem', name: label });
    fireEvent.click(item);
    return menu;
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
        const reads: HttpRequestConfig[] = [];
        // What the server reads of a modal's record.
        let answer: ActionModal = {};
        let client: HttpClient;
        beforeEach(() => {
            reads.length = 0;
            answer = {};
            client = http.getClient();
            http.setClient({
                request: async (config) => {
                    reads.push(config);
                    return { status: 200, data: JSON.stringify(answer), headers: {} };
                },
            });
        });
        afterEach(() => http.setClient(client));

        it('runs at its endpoint on the record as it is chosen, when it has no modal', async () => {
            await scene.show(list([feature]));
            await run('Async traits', 'Feature');
            await waitFor(() => expect(visits).toHaveLength(1));
            const [visit] = visits;
            expect([visit.method, visit.path]).toEqual(['post', '/admin/posts/2/actions/feature']);
            expect(visit.data).toEqual({});
            await scene.audit();
        });

        it("runs at the resource's endpoint from the list's toolbar, when it runs on no record", async () => {
            await scene.show(list([], [sync]));
            const [menu] = await find({ role: 'button', name: { message: 'actions.more' } });
            fireEvent.click(menu);
            const [item] = await find({ role: 'menuitem', name: 'Sync feeds' });
            fireEvent.click(item);
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['post', '/admin/posts/actions/sync']);
            await scene.audit();
        });

        it('asks for confirmation first, and runs once the user confirms', async () => {
            await scene.show(list([publish]));
            await run('Rust in production', 'Publish');
            const [dialog] = await find({ role: 'alertdialog', name: 'Publish the post?' });
            expect(visits, 'nothing runs before the user confirms').toEqual([]);
            fireEvent.click(within(dialog).getByRole('button', { name: 'Publish now' }));
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['post', '/admin/posts/1/actions/publish']);
            await scene.audit();
        });

        it("runs nothing as the user cancels, and gives the focus back to the row's menu", async () => {
            await scene.show(list([publish]));
            const menu = await run('Rust in production', 'Publish');
            const [dialog] = await find({ role: 'alertdialog', name: 'Publish the post?' });
            fireEvent.click(within(dialog).getByRole('button', { name: message({ message: 'actions.cancel' }) }));
            await waitFor(() => expect(dialog.isConnected).toBe(false));
            await waitFor(() => expect(document.activeElement).toBe(menu));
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
            answer = { heading: 'Schedule “Async traits”', fill: { note: 'For Friday' } };
            await scene.show(list([schedule]));
            await run('Async traits', 'Schedule');
            const [dialog] = await find({ role: 'dialog', name: 'Schedule “Async traits”' });
            await waitFor(() =>
                expect(within(dialog).getByRole('textbox', { name: 'Note' })).toHaveProperty('value', 'For Friday'),
            );
            expect(reads.map(({ method, url, params }) => [method, url, params])).toEqual([
                ['get', '/admin/posts/2/action-modal', { action: 'schedule' }],
            ]);
            fireEvent.click(within(dialog).getByRole('button', { name: message({ message: 'actions.cancel' }) }));
            await waitFor(() => expect(dialog.isConnected).toBe(false));

            await run('Async traits', 'Schedule');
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
    });
}
