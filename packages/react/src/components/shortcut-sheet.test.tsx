// @vitest-environment jsdom
import { setPlatform } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useRef } from 'react';
import { afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { ShortcutSheet } from '@/components/shortcut-sheet';
import { useKeyBindings } from '@/hooks/use-key-bindings';

beforeAll(() => {
    // UI SDK's stubs for a popup in jsdom, which has no top layer, and the window's width, which it doesn't measure.
    HTMLElement.prototype.showPopover ??= function () {};
    HTMLElement.prototype.hidePopover ??= function () {};
    Element.prototype.getAnimations ??= () => [];
    document.head.append(
        Object.assign(document.createElement('style'), { textContent: '[popover] { display: block !important }' }),
    );
    window.matchMedia ??= (query: string) =>
        ({
            matches: false,
            media: query,
            addEventListener() {},
            removeEventListener() {},
        }) as unknown as MediaQueryList;
});

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Bindings() {
    const row = useRef<HTMLButtonElement>(null);
    useKeyBindings([
        { id: 'palette', label: 'Open the command palette', keys: 'mod+k', isPanel: true, run: () => {} },
        { id: 'save', label: 'Save', keys: 'mod+s', run: () => {} },
        { id: 'archive', label: 'Archive', keys: 'mod+e', isEnabled: () => false, run: () => {} },
    ]);
    useKeyBindings([{ id: 'approve', label: 'Approve', keys: 'a', scope: row, run: () => {} }]);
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

/** The sheet, opened once the bindings have registered, as `?` opens it on a page. */
function openSheet() {
    const { rerender } = render(
        <>
            <Bindings />
            <ShortcutSheet open={false} onOpenChange={() => {}} />
        </>,
    );
    act(() => screen.getByText('Row').focus());
    rerender(
        <>
            <Bindings />
            <ShortcutSheet open onOpenChange={() => {}} />
        </>,
    );
    return screen.getByRole('dialog', { name: 'Keyboard shortcuts' });
}

describe('ShortcutSheet', () => {
    it('lists the shortcuts that can run as it opens, with their keys as UI SDK writes them', () => {
        const sheet = openSheet();
        const panel = within(sheet).getByRole('region', { name: 'Panel' });
        expect(within(panel).getByText('Open the command palette')).toBeTruthy();
        expect([...panel.querySelectorAll('[data-slot="kbd"]')].map((kbd) => kbd.textContent)).toEqual(['⁦Ctrl+K⁩']);
        expect(within(panel).getByText('Control+K')).toBeTruthy();

        const page = within(sheet).getByRole('region', { name: 'This page' });
        expect(within(page).getByText('Save')).toBeTruthy();
        expect(within(page).queryByText('Archive'), "an action that can't run now").toBeNull();
        expect(within(page).getByText('Approve')).toBeTruthy();
        expect(within(page).getByText('On the row that has the focus')).toBeTruthy();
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
