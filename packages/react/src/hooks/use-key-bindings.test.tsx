// @vitest-environment jsdom
import {
    type Action,
    type RecordActionState,
    type Resource,
    isSingleKey,
    availableKeys,
    writeSingleKeys,
} from '@halogenhq/core';
import { matchesShortcut } from '@ui-sdk/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useRef } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { RecordActions } from '@/components/actions/record-actions';
import type { ActionRunner } from '@/components/actions/action-runner';
import { useKeyBindings, useRowKeyBindings, useSingleKeyShortcuts } from '@/hooks/use-key-bindings';

const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false, keyBindings: 'a' };

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Binding({ keys, run, label = 'Run' }: { keys: string; run: () => void; label?: string }) {
    useKeyBindings([{ id: label, label, keys, run }]);
    return <button>{label}</button>;
}

// A list of cards, each with the states of its actions.
function Cards({ rows, run }: { rows: Record<string, Record<string, RecordActionState>>; run: (ran: string) => void }) {
    const list = useRef<HTMLUListElement>(null);
    useRowKeyBindings([approve], list, (key) => ({
        states: rows[key],
        run: (action) => run(`${action.name} ${key}`),
        running: undefined,
    }));
    return (
        <ul ref={list} data-halogen-table="">
            {Object.keys(rows).map((key) => (
                <li key={key} data-record-row={key}>
                    <button>{key}</button>
                </li>
            ))}
        </ul>
    );
}

function SingleKeySwitch() {
    const enabled = useSingleKeyShortcuts();
    return <button onClick={() => writeSingleKeys(!enabled)}>{enabled ? 'on' : 'off'}</button>;
}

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

// What the schema's bindings rely on: punctuation on a Russian layout, a letter under Cyrillic, ⌥ with punctuation.
describe("the schema's key bindings on UI SDK's matchesShortcut", () => {
    it.each<[string, 'apple' | 'other', Press]>([
        [',', 'other', { code: 'Slash', key: ',', shift: true }],
        ['mod+k', 'apple', { code: 'KeyK', key: 'л', mod: true }],
        ['alt+,', 'apple', { code: 'Comma', key: '≤', alt: true }],
    ])('matches %s on %s', (binding, platform, keys) => {
        setPlatform(platform);
        expect(matchesShortcut(press(platform, keys), binding)).toBe(true);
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
});

describe('useRowKeyBindings', () => {
    it('registers once for a list and runs on its row that has the focus, unless that row disables the action', () => {
        const run = vi.fn();
        const other = vi.fn();
        render(
            <>
                <Cards
                    rows={{
                        One: { approve: {} },
                        Two: { approve: {} },
                        Three: {},
                        Four: { approve: { disabled: true } },
                    }}
                    run={run}
                />
                <Cards rows={{ Five: { approve: {} } }} run={other} />
            </>,
        );
        const pressOn = (name: string) => {
            const button = screen.getByText(name);
            act(() => button.focus());
            fireEvent.keyDown(button, { key: 'a', code: 'KeyA' });
        };
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(run).not.toHaveBeenCalled();
        for (const name of ['Two', 'One', 'Three', 'Four']) pressOn(name);
        expect(run.mock.calls).toEqual([['approve Two'], ['approve One']]);
        expect(other).not.toHaveBeenCalled();
        pressOn('Five');
        expect(other.mock.calls).toEqual([['approve Five']]);
        expect(run).toHaveBeenCalledTimes(2);

        pressOn('One');
        expect(shortcuts.list().filter(({ keys }) => keys === 'a')).toHaveLength(1);
        act(() => screen.getByText('One').blur());
        expect(shortcuts.list().filter(({ keys }) => keys === 'a')).toEqual([]);
    });
});

describe('RecordActions', () => {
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
