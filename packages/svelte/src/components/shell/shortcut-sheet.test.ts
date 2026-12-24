// @vitest-environment jsdom
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { setPlatform } from '@ui-sdk/core/testing';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { useKeyBindings } from '@/lib/use-key-bindings.svelte';
import { useNavigation } from '@/lib/use-row-navigation.svelte';
import { render } from '@/test/render';
import Shortcuts from '@/test/shortcuts.svelte';

beforeEach(() => setPlatform('other'));
afterEach(() => localStorage.clear());

const run = () => {};

function bind() {
    useKeyBindings(() => [
        { id: 'palette', label: 'Open the command palette', keys: 'mod+k', isPanel: true, run },
        { id: 'save', label: 'Save', keys: 'mod+s', run },
        { id: 'archive', label: 'Archive', keys: 'mod+e', isEnabled: () => false, run },
    ]);
    useKeyBindings(() => [{ id: 'approve', label: 'Approve', keys: 'a', onRow: true, run }]);
}

// Once the bindings have registered, as `?` opens the sheet on a page.
async function openSheet(use: () => void = bind) {
    const { rerender } = render(Shortcuts, { use });
    await rerender({ open: true });
    return screen.findByRole('dialog', { name: 'Keyboard shortcuts' });
}

describe('ShortcutSheet', () => {
    it('lists the shortcuts that can run as it opens, with their keys as UI SDK writes them', async () => {
        const sheet = await openSheet();
        const panel = within(sheet).getByRole('region', { name: 'Everywhere' });
        expect(within(panel).getByText('Open the command palette')).toBeTruthy();
        expect([...panel.querySelectorAll('[data-slot="kbd"]')].map((kbd) => kbd.textContent)).toEqual([
            '⁦Ctrl+K⁩',
            '⁦Ctrl+B⁩',
        ]);
        expect(within(panel).getByText('Control+K')).toBeTruthy();

        const page = within(sheet).getByRole('region', { name: 'This page' });
        expect(within(page).getByText('Save')).toBeTruthy();
        expect(within(page).queryByText('Archive'), "an action that can't run now").toBeNull();
        expect(within(page).getByText('On the row that has the focus')).toBeTruthy();
    });

    it("lists a board's keys while the page shows one", async () => {
        const sheet = await openSheet(() => useNavigation('cards'));
        const cards = within(sheet).getByRole('region', { name: 'Cards of the board' });
        expect(within(cards).getByText('Move to the column on the left')).toBeTruthy();
        expect(within(sheet).queryByRole('region', { name: 'Rows of the table' })).toBeNull();
    });

    it('opens with the focus on itself, so a Space read as scrolling turns no setting off', async () => {
        const sheet = await openSheet();
        await waitFor(() => expect(document.activeElement).toBe(sheet));
    });

    it('closes on Escape', async () => {
        const sheet = await openSheet();
        await waitFor(() => expect(document.activeElement).toBe(sheet));
        await fireEvent.keyDown(sheet, { key: 'Escape' });
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    });

    it('turns single keys off', async () => {
        const toggle = within(await openSheet()).getByRole('switch', { name: 'Single-key shortcuts' });
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        await fireEvent.click(toggle);
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        expect(localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');
    });
});
