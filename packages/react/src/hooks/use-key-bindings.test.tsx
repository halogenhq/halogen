// @vitest-environment jsdom
import type { Action, Resource } from '@halogenhq/core';
import { matchesShortcut } from '@ui-sdk/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useRef } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { RecordActions } from '@/components/actions/record-actions';
import type { ActionRunner } from '@/components/actions/action-runner';
import { availableKeys, isSingleKey, useKeyBindings, useSingleKeyShortcuts } from '@/hooks/use-key-bindings';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Binding({ keys, run, label = 'Run' }: { keys: string; run: () => void; label?: string }) {
    const element = useRef<HTMLButtonElement>(null);
    useKeyBindings([{ id: label, label, keys, run, scope: element }]);
    return <button ref={element}>{label}</button>;
}

function SingleKeySwitch() {
    const [enabled, setEnabled] = useSingleKeyShortcuts();
    return <button onClick={() => setEnabled(!enabled)}>{enabled ? 'on' : 'off'}</button>;
}

/**
 * A key press as a keyboard's layout types it: the physical key's `code`, the character it types with the modifiers
 * held, and the modifiers. `mod` holds ⌘ on Apple devices and Ctrl elsewhere.
 */
type Press = { code: string; key: string; mod?: boolean; alt?: boolean; shift?: boolean };

function press(platform: 'apple' | 'other', { code, key, mod = false, alt = false, shift = false }: Press) {
    return new KeyboardEvent('keydown', {
        code,
        key,
        metaKey: mod && platform === 'apple',
        ctrlKey: mod && platform === 'other',
        altKey: alt,
        shiftKey: shift,
    });
}

describe("the schema's key bindings on UI SDK's matchesShortcut", () => {
    // How the user types each binding that `KeyBinding` writes with a punctuation key, a letter or a digit: on a US
    // layout, and on a Russian one, where `,` is Shift with the `/` key, `.` is the `/` key, `/` is Shift with `\`, `?`
    // is Shift with 7, and the letters type Cyrillic.
    const bindings: [binding: string, platforms: ('apple' | 'other')[], layouts: Record<string, Press>][] = [
        [',', ['apple', 'other'], { us: { code: 'Comma', key: ',' }, ru: { code: 'Slash', key: ',', shift: true } }],
        ['.', ['apple', 'other'], { us: { code: 'Period', key: '.' }, ru: { code: 'Slash', key: '.' } }],
        [
            '/',
            ['apple', 'other'],
            { us: { code: 'Slash', key: '/' }, ru: { code: 'Backslash', key: '/', shift: true } },
        ],
        [
            '?',
            ['apple', 'other'],
            { us: { code: 'Slash', key: '?', shift: true }, ru: { code: 'Digit7', key: '?', shift: true } },
        ],
        [
            'mod+,',
            ['apple', 'other'],
            { us: { code: 'Comma', key: ',', mod: true }, ru: { code: 'Slash', key: ',', mod: true, shift: true } },
        ],
        [
            'mod+.',
            ['apple', 'other'],
            { us: { code: 'Period', key: '.', mod: true }, ru: { code: 'Slash', key: '.', mod: true } },
        ],
        [
            'mod+/',
            ['apple', 'other'],
            { us: { code: 'Slash', key: '/', mod: true }, ru: { code: 'Backslash', key: '/', mod: true, shift: true } },
        ],
        [
            'mod+?',
            ['apple', 'other'],
            {
                us: { code: 'Slash', key: '?', mod: true, shift: true },
                ru: { code: 'Digit7', key: '?', mod: true, shift: true },
            },
        ],
        ['a', ['apple', 'other'], { us: { code: 'KeyA', key: 'a' }, ru: { code: 'KeyA', key: 'ф' } }],
        [
            'mod+k',
            ['apple', 'other'],
            { us: { code: 'KeyK', key: 'k', mod: true }, ru: { code: 'KeyK', key: 'л', mod: true } },
        ],
        [
            'mod+shift+p',
            ['apple', 'other'],
            {
                us: { code: 'KeyP', key: 'P', mod: true, shift: true },
                ru: { code: 'KeyP', key: 'З', mod: true, shift: true },
            },
        ],
        // ⌥ on macOS types another character, which UI SDK matches a letter or a digit by its key's place.
        [
            'alt+shift+p',
            ['apple'],
            {
                us: { code: 'KeyP', key: '∏', alt: true, shift: true },
                ru: { code: 'KeyP', key: '’', alt: true, shift: true },
            },
        ],
        [
            'alt+1',
            ['apple'],
            { us: { code: 'Digit1', key: '¡', alt: true }, ru: { code: 'Digit1', key: '!', alt: true } },
        ],
        [
            'alt+shift+p',
            ['other'],
            {
                us: { code: 'KeyP', key: 'P', alt: true, shift: true },
                ru: { code: 'KeyP', key: 'З', alt: true, shift: true },
            },
        ],
        [
            'alt+1',
            ['other'],
            { us: { code: 'Digit1', key: '1', alt: true }, ru: { code: 'Digit1', key: '1', alt: true } },
        ],
    ];

    for (const [binding, platforms, layouts] of bindings) {
        for (const platform of platforms) {
            for (const [layout, keys] of Object.entries(layouts)) {
                it(`matches ${binding} on ${platform === 'apple' ? 'macOS' : 'Windows and Linux'} with a ${layout} layout`, () => {
                    setPlatform(platform);
                    expect(matchesShortcut(press(platform, keys), binding)).toBe(true);
                });
            }
        }
    }

    // The builder refuses Alt with `,`, `.` or `/`, and Shift with `,` or `.`, at boot, since UI SDK matches punctuation
    // only by the character typed, which ⌥ on macOS and Shift on a US layout change (vercel-labs/ui#1974). When one of
    // these matches, a UI SDK release has fixed it, and the refusal in `crates/halogen/src/action/key_binding.rs` goes.
    it.each<[string, Press]>([
        ['alt+,', { code: 'Comma', key: '≤', alt: true }],
        ['alt+.', { code: 'Period', key: '≥', alt: true }],
        ['alt+/', { code: 'Slash', key: '÷', alt: true }],
        ['alt+?', { code: 'Slash', key: '¿', alt: true, shift: true }],
        ['mod+alt+,', { code: 'Comma', key: '≤', mod: true, alt: true }],
    ])('still misses %s on macOS, which the builder refuses', (binding, keys) => {
        setPlatform('apple');
        expect(matchesShortcut(press('apple', keys), binding)).toBe(false);
    });

    it.each<[string, Press]>([
        ['shift+,', { code: 'Comma', key: '<', shift: true }],
        ['shift+.', { code: 'Period', key: '>', shift: true }],
        ['mod+shift+,', { code: 'Comma', key: '<', mod: true, shift: true }],
    ])('still misses %s on a US layout, which the builder refuses', (binding, keys) => {
        for (const platform of ['apple', 'other'] as const) {
            setPlatform(platform);
            expect(matchesShortcut(press(platform, keys), binding)).toBe(false);
        }
    });
});

describe('isSingleKey', () => {
    it('tells single-key shortcuts from those with mod or alt', () => {
        expect(isSingleKey('a')).toBe(true);
        expect(isSingleKey('shift+a')).toBe(true);
        expect(isSingleKey('?')).toBe(true);
        expect(isSingleKey('mod+a')).toBe(false);
        expect(isSingleKey('alt+shift+p')).toBe(false);
        expect(isSingleKey('delete')).toBe(false);
        expect(isSingleKey('shift+enter')).toBe(false);
    });
});

describe('useKeyBindings', () => {
    it('runs a binding, a single key outside a field only, and one with Ctrl in a field too', () => {
        const approve = vi.fn();
        const save = vi.fn();
        render(
            <>
                <Binding keys="a" run={approve} label="Approve" />
                <Binding keys="mod+s" run={save} label="Save" />
                <input aria-label="Title" />
            </>,
        );

        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(approve).toHaveBeenCalledTimes(1);

        const field = screen.getByLabelText('Title');
        fireEvent.keyDown(field, { key: 'a', code: 'KeyA' });
        expect(approve).toHaveBeenCalledTimes(1);

        const event = fireEvent.keyDown(field, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(save).toHaveBeenCalledTimes(1);
        expect(event).toBe(false);
    });

    it('takes mod as ⌘ on Apple devices and Ctrl elsewhere', () => {
        const save = vi.fn();
        render(<Binding keys="mod+s" run={save} />);
        setPlatform('apple');
        fireEvent.keyDown(document.body, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(save).not.toHaveBeenCalled();
        fireEvent.keyDown(document.body, { key: 's', code: 'KeyS', metaKey: true });
        expect(save).toHaveBeenCalledTimes(1);
    });

    it('matches Alt with a letter by its place, whatever character it types, and ? however Shift types it', () => {
        setPlatform('apple');
        const publish = vi.fn();
        const help = vi.fn();
        render(
            <>
                <Binding keys="alt+shift+p" run={publish} label="Publish" />
                <Binding keys="?" run={help} label="Help" />
            </>,
        );
        fireEvent.keyDown(document.body, { key: '∏', code: 'KeyP', altKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(1);
        fireEvent.keyDown(document.body, { key: '?', code: 'Slash', shiftKey: true });
        expect(help).toHaveBeenCalledTimes(1);
    });

    it('runs one action on each of its bindings, and stops its single keys once the user turns them off', () => {
        const publish = vi.fn();
        const approve = vi.fn();
        render(
            <>
                <SingleKeySwitch />
                <Binding keys="p mod+shift+p" run={publish} label="Publish" />
                <Binding keys="a" run={approve} label="Approve" />
            </>,
        );
        fireEvent.keyDown(document.body, { key: 'p', code: 'KeyP' });
        fireEvent.keyDown(document.body, { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(2);

        fireEvent.click(screen.getByText('on'));
        expect(window.localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');
        expect(availableKeys('p mod+shift+p')).toBe('mod+shift+p');

        fireEvent.keyDown(document.body, { key: 'p', code: 'KeyP' });
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        fireEvent.keyDown(document.body, { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(3);
        expect(approve).not.toHaveBeenCalled();
    });

    it("runs a row's binding on the row that has the focus", () => {
        const first = vi.fn();
        const second = vi.fn();
        render(
            <table>
                <tbody>
                    <tr data-record-row="">
                        <td>
                            <Binding keys="a" run={first} label="First" />
                        </td>
                    </tr>
                    <tr data-record-row="">
                        <td>
                            <Binding keys="a" run={second} label="Second" />
                        </td>
                    </tr>
                </tbody>
            </table>,
        );

        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(first).not.toHaveBeenCalled();
        expect(second).not.toHaveBeenCalled();

        const button = screen.getByText('Second');
        act(() => button.focus());
        fireEvent.keyDown(button, { key: 'a', code: 'KeyA' });
        expect(first).not.toHaveBeenCalled();
        expect(second).toHaveBeenCalledTimes(1);

        act(() => button.blur());
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(second).toHaveBeenCalledTimes(1);
    });
});

describe('RecordActions', () => {
    const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false, keyBindings: 'a' };
    const resource = { slug: 'comments', modelLabel: 'comment', recordRouteKeyName: 'id' } as Resource;
    const runner = (run: ActionRunner['run'], running: string | null = null): ActionRunner => ({
        run,
        running,
        modal: null,
    });

    it("runs an action that the record shows from its key binding, and not one that's disabled", () => {
        const run = vi.fn();
        const { rerender } = render(
            <RecordActions
                items={[approve]}
                states={{ approve: {} }}
                resource={resource}
                record={{ id: 7 }}
                recordUrl="/admin/comments/7"
                runner={runner(run)}
                view="button"
            />,
        );
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(run).toHaveBeenCalledWith(
            approve,
            '/admin/comments/7/actions/approve',
            document.body,
            expect.anything(),
        );

        rerender(
            <RecordActions
                items={[approve]}
                states={{ approve: { disabled: true } }}
                resource={resource}
                record={{ id: 7 }}
                recordUrl="/admin/comments/7"
                runner={runner(run)}
                view="button"
            />,
        );
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(run).toHaveBeenCalledTimes(1);
    });
});
