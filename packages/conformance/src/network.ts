import type { Action, Resource } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/dom';
import { afterEach, describe, expect, it } from 'vitest';
import { click, find, get, server, stage } from './harness';
import { posts, records } from './posts';
import type { Mount } from './scene';

const FAILED = "This part didn't load. Try again, or reload the page.";

const publish: Action = { name: 'publish', label: 'Publish', requiresConfirmation: true };
const exporting: Action = { name: 'export', label: 'Export', requiresConfirmation: false, resourceAction: true };
const exporter = {
    columns: [{ name: 'title', label: 'Title', selected: true }],
    formats: ['csv', 'xlsx'],
} as unknown as Resource['table']['exporter'];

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
        server();
        afterEach(() => {
            network.isDown = false;
        });

        const show = () =>
            scene.show({
                resourcePage: 'index',
                resource: { ...posts, table: { ...posts.table, recordActions: [publish], exporter } },
                records: records.slice(0, 1),
                headerActions: [exporting],
                props: { page: { recordActions: { '1': { publish: {} } } } },
            });

        it.each([
            ['Publish', 'alertdialog', 'Publish “Rust in production”'],
            ['Export', 'dialog', 'Export posts'],
        ])('opens from %s once the network is back', async (label, role, heading) => {
            await show();
            network.isDown = true;
            await click(await get('button', label));
            await find({ text: FAILED });
            await click(await get('button', label));
            await find({ text: FAILED });
            expect(screen.queryByRole(role)).toBeNull();

            network.isDown = false;
            await click(await get('button', label));
            await get(role, heading);
            await waitFor(() => expect(screen.queryByText(FAILED)).toBeNull());
        });
    });
}
