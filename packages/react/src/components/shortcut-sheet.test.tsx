// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useRef } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { ShortcutSheet } from '@/components/shortcut-sheet';
import { useKeyBindings } from '@/hooks/use-key-bindings';

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Bindings() {
    const row = useRef<HTMLButtonElement>(null);
    useKeyBindings([
        { id: 'palette', label: 'Open the command palette', keys: ['mod+k'], isPanel: true, run: () => {} },
        { id: 'save', label: 'Save', keys: ['mod+s'], run: () => {} },
    ]);
    useKeyBindings([{ id: 'approve', label: 'Approve', keys: ['a'], scope: row, run: () => {} }]);
    return (
        <table>
            <tbody>
                <tr data-record-row="">
                    <td>
                        <button ref={row}>Row</button>
                    </td>
                </tr>
            </tbody>
        </table>
    );
}

describe('ShortcutSheet', () => {
    it("lists the panel's shortcuts and the page's in Kbd, and turns single keys off", () => {
        render(
            <>
                <Bindings />
                <ShortcutSheet open onOpenChange={() => {}} />
            </>,
        );
        const sheet = screen.getByRole('dialog', { name: 'Keyboard shortcuts' });
        const panel = within(sheet).getByRole('region', { name: 'Panel' });
        expect(within(panel).getByText('Open the command palette')).toBeTruthy();
        expect([...panel.querySelectorAll('[data-slot="kbd"]')].map((kbd) => kbd.textContent)).toEqual(['Ctrl', 'K']);

        const page = within(sheet).getByRole('region', { name: 'This page' });
        expect(within(page).getByText('Save')).toBeTruthy();
        expect(within(page).getByText('On the row that has the focus')).toBeTruthy();

        const toggle = within(sheet).getByRole('switch', { name: 'Single-key shortcuts' });
        expect(toggle.getAttribute('aria-checked')).toBe('true');
        fireEvent.click(toggle);
        expect(toggle.getAttribute('aria-checked')).toBe('false');
        expect(window.localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');
    });
});
