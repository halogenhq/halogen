import type { Action, Resource } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it } from 'vitest';
import { click, find, get, server, settle, stage } from './harness';
import { posts, records } from './posts';
import type { Mount } from './scene';

const FAILED = "This part didn't load. Try again, or reload the page.";

const schedule: Action = {
    name: 'schedule',
    label: 'Schedule',
    requiresConfirmation: false,
    recordModal: true,
    extraFooterActions: [{ name: 'discard', label: 'Discard', requiresConfirmation: true }],
};
const importing: Action = { name: 'import', label: 'Import', requiresConfirmation: false, resourceAction: true };
const exporting: Action = { name: 'export', label: 'Export', requiresConfirmation: false, resourceAction: true };
const exporter = {
    columns: [{ name: 'title', label: 'Title', selected: true }],
    formats: ['csv', 'xlsx'],
} as unknown as Resource['table']['exporter'];
const importer = {
    columns: [{ name: 'title', label: 'Title', guesses: ['Title'], requiredMapping: true }],
    maxRows: 100,
    maxFileSize: 1024,
    delimiter: ',',
} as unknown as Resource['table']['importer'];

export type NetworkOptions = {
    // Renders each case's scene.
    mount: Mount;
    // While it is down, the code of the actions' dialogs fails to load. The binding mocks the renderer's imports of it.
    network: { isDown: boolean };
};

// Registers a Vitest test for each dialog whose code the network dropped, which the user opens again from its trigger.
export function runNetwork({ mount, network }: NetworkOptions): void {
    describe('a dialog that the network dropped', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const { answers } = server();
        afterEach(() => {
            network.isDown = false;
        });

        const show = (recordActions: Action[], headerActions: Action[] = []) =>
            scene.show({
                resourcePage: 'index',
                resource: { ...posts, table: { ...posts.table, recordActions, importer, exporter } },
                records: records.slice(0, 1),
                headerActions,
                props: { page: { recordActions: { '1': { schedule: {} } } } },
            });
        // The page holds one notice, whichever dialog failed last.
        const fails = async (trigger: HTMLElement) => {
            await click(trigger);
            await find({ text: FAILED });
            await settle();
            expect(screen.getAllByText(FAILED)).toHaveLength(1);
            expect(screen.queryByRole('alertdialog')).toBeNull();
        };
        const isGone = () => waitFor(() => expect(screen.queryByText(FAILED)).toBeNull());

        // A renderer loads each dialog's code once, so each test has dialogs of its own.
        it('opens from its button once the network is back, over another dialog too', async () => {
            answers(() => ({ footerActions: { discard: {} } }));
            await show([schedule]);
            network.isDown = true;
            await fails(await get('button', 'Schedule'));
            await fails(await get('button', 'Schedule'));

            network.isDown = false;
            await click(await get('button', 'Schedule'));
            const dialog = within(await get('dialog', 'Schedule “Rust in production”'));
            await isGone();
            const discard = () => dialog.getByRole('button', { name: 'Discard' });
            await waitFor(() => expect(discard()).toHaveProperty('disabled', false));
            network.isDown = true;
            await fails(discard());
            network.isDown = false;
            await click(discard());
            await get('alertdialog', 'Discard');
            await isGone();
        });

        it('opens alone from its button once the network is back, after another one failed too', async () => {
            await show([], [importing, exporting]);
            network.isDown = true;
            await fails(await get('button', 'Export'));
            await fails(await get('button', 'Import'));

            network.isDown = false;
            for (const [label, heading] of [
                ['Export', 'Export posts'],
                ['Import', 'Import posts'],
            ]) {
                await click(await get('button', label));
                const dialog = await get('dialog', heading);
                await isGone();
                await settle();
                expect(screen.getAllByRole('dialog', { hidden: true })).toHaveLength(1);
                await click(within(dialog).getByRole('button', { name: 'Cancel' }));
                await waitFor(() => expect(dialog.isConnected).toBe(false));
            }
        });
    });
}
