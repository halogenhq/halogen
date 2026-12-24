// @vitest-environment jsdom
import { setPlatform } from '@ui-sdk/core/testing';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { ShortcutSheet } from '@/components/shell/shortcut-sheet';
import { SidebarProvider } from '@/components/ui/sidebar';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useNavigation } from '@/hooks/use-row-navigation';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Bindings() {
    useKeyBindings([
        { id: 'palette', label: 'Open the command palette', keys: 'mod+k', isPanel: true, run: () => {} },
        { id: 'save', label: 'Save', keys: 'mod+s', run: () => {} },
        { id: 'archive', label: 'Archive', keys: 'mod+e', isEnabled: () => false, run: () => {} },
    ]);
    useKeyBindings([{ id: 'approve', label: 'Approve', keys: 'a', onRow: true, run: () => {} }]);
    return null;
}

// Once the bindings have registered, as `?` opens the sheet on a page.
function openSheet(page?: ReactNode) {
    const { rerender } = render(
        <SidebarProvider>
            <Bindings />
            {page}
            <ShortcutSheet open={false} onOpenChange={() => {}} />
        </SidebarProvider>,
    );
    rerender(
        <SidebarProvider>
            <Bindings />
            {page}
            <ShortcutSheet open onOpenChange={() => {}} />
        </SidebarProvider>,
    );
    return screen.getByRole('dialog', { name: 'Keyboard shortcuts' });
}

describe('ShortcutSheet', () => {
    it('lists the shortcuts that can run as it opens, with their keys as UI SDK writes them', () => {
        const sheet = openSheet();
        const panel = within(sheet).getByRole('region', { name: 'Everywhere' });
        expect(within(panel).getByText('Open the command palette')).toBeTruthy();
        expect([...panel.querySelectorAll('[data-slot="kbd"]')].map((kbd) => kbd.textContent)).toEqual([
            '⁦Ctrl+K⁩',
            '⁦Ctrl+B⁩',
        ]);
        expect(within(panel).getByText('Toggle sidebar')).toBeTruthy();
        expect(within(panel).getByText('Control+K')).toBeTruthy();

        const page = within(sheet).getByRole('region', { name: 'This page' });
        expect(within(page).getByText('Save')).toBeTruthy();
        expect(within(page).queryByText('Archive'), "an action that can't run now").toBeNull();
        expect(within(page).getByText('Approve')).toBeTruthy();
        expect(within(page).getByText('On the row that has the focus')).toBeTruthy();
    });

    it("lists a board's keys while the page shows one", () => {
        function Board() {
            useNavigation('cards');
            return null;
        }
        const sheet = openSheet(<Board />);
        const cards = within(sheet).getByRole('region', { name: 'Cards of the board' });
        expect(within(cards).getByText('Move to the column on the left')).toBeTruthy();
        expect(within(sheet).queryByRole('region', { name: 'Rows of the table' })).toBeNull();
    });

    it('opens with the focus on itself, so a Space read as scrolling turns no setting off', async () => {
        const sheet = openSheet();
        await waitFor(() => expect(document.activeElement).toBe(sheet));
    });

    it('turns single keys off', () => {
        const sheet = openSheet();
        const toggle = within(sheet).getByRole('switch', { name: 'Single-key shortcuts' });
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        fireEvent.click(toggle);
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        expect(window.localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');
    });
});
