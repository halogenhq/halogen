// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useRef } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { RecordActions } from '@/components/actions/record-actions';
import type { ActionRunner } from '@/components/actions/action-runner';
import {
    isSingleKey,
    tinykeysBinding,
    useKeyBindingListener,
    useKeyBindings,
    useSingleKeyShortcuts,
} from '@/hooks/use-key-bindings';
import type { Action, Resource } from '@/types';

afterEach(() => {
    cleanup();
    window.localStorage.clear();
});

function Listener() {
    useKeyBindingListener();
    return null;
}

function Binding({ keys, run, label = 'Run' }: { keys: string[]; run: () => void; label?: string }) {
    const element = useRef<HTMLButtonElement>(null);
    useKeyBindings([{ id: label, label, keys, run, scope: element }]);
    return <button ref={element}>{label}</button>;
}

function SingleKeySwitch() {
    const [enabled, setEnabled] = useSingleKeyShortcuts();
    return <button onClick={() => setEnabled(!enabled)}>{enabled ? 'on' : 'off'}</button>;
}

describe('tinykeysBinding', () => {
    it('writes a binding in tinykeys syntax, matching what Shift and Alt change by its place', () => {
        expect(tinykeysBinding('mod+s')).toBe('$mod+s');
        expect(tinykeysBinding('mod+shift+p')).toBe('$mod+Shift+p');
        expect(tinykeysBinding('alt+shift+p')).toBe('Alt+Shift+(keyp)');
        expect(tinykeysBinding('shift+1')).toBe('Shift+(digit1)');
        expect(tinykeysBinding('mod+,')).toBe('$mod+,');
        expect(tinykeysBinding('alt+.')).toBe('Alt+(period)');
        expect(tinykeysBinding('shift+/')).toBe('Shift+?');
        expect(tinykeysBinding('mod+enter')).toBe('$mod+enter');
        expect(tinykeysBinding('del')).toBe('delete');
        expect(tinykeysBinding('a')).toBe('a');
    });

    it('tells single-key shortcuts from those with mod or alt', () => {
        expect(isSingleKey('a')).toBe(true);
        expect(isSingleKey('shift+/')).toBe(true);
        expect(isSingleKey('mod+a')).toBe(false);
        expect(isSingleKey('alt+shift+p')).toBe(false);
        expect(isSingleKey('del')).toBe(false);
    });
});

describe('useKeyBindingListener', () => {
    it('runs a binding, a single key outside a field only, and one with Ctrl in a field too', () => {
        const approve = vi.fn();
        const save = vi.fn();
        render(
            <>
                <Listener />
                <Binding keys={['a']} run={approve} label="Approve" />
                <Binding keys={['mod+s']} run={save} label="Save" />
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

    it('matches Alt with a letter by its place, whatever character it types', () => {
        const publish = vi.fn();
        render(
            <>
                <Listener />
                <Binding keys={['alt+shift+p']} run={publish} />
            </>,
        );
        fireEvent.keyDown(document.body, { key: '∏', code: 'KeyP', altKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(1);
    });

    it('leaves the keys of a dialog to it', () => {
        const approve = vi.fn();
        render(
            <>
                <Listener />
                <Binding keys={['a']} run={approve} />
                <div role="dialog">
                    <button>Inside</button>
                </div>
            </>,
        );
        fireEvent.keyDown(screen.getByText('Inside'), { key: 'a', code: 'KeyA' });
        expect(approve).not.toHaveBeenCalled();
    });

    it('stops single-key shortcuts once the user turns them off', () => {
        const approve = vi.fn();
        const save = vi.fn();
        render(
            <>
                <Listener />
                <SingleKeySwitch />
                <Binding keys={['a']} run={approve} label="Approve" />
                <Binding keys={['mod+s']} run={save} label="Save" />
            </>,
        );
        fireEvent.click(screen.getByText('on'));
        expect(window.localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');

        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        fireEvent.keyDown(document.body, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(approve).not.toHaveBeenCalled();
        expect(save).toHaveBeenCalledTimes(1);
    });

    it("runs a row's binding on the row that has the focus", () => {
        const first = vi.fn();
        const second = vi.fn();
        render(
            <>
                <Listener />
                <table>
                    <tbody>
                        <tr data-record-row="">
                            <td>
                                <Binding keys={['a']} run={first} label="First" />
                            </td>
                        </tr>
                        <tr data-record-row="">
                            <td>
                                <Binding keys={['a']} run={second} label="Second" />
                            </td>
                        </tr>
                    </tbody>
                </table>
            </>,
        );

        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(first).not.toHaveBeenCalled();
        expect(second).not.toHaveBeenCalled();

        const button = screen.getByText('Second');
        act(() => button.focus());
        fireEvent.keyDown(button, { key: 'a', code: 'KeyA' });
        expect(first).not.toHaveBeenCalled();
        expect(second).toHaveBeenCalledTimes(1);
    });
});

describe('RecordActions', () => {
    const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false, keyBindings: ['a'] };
    const resource = { slug: 'comments', modelLabel: 'comment', recordRouteKeyName: 'id' } as Resource;
    const runner = (run: ActionRunner['run'], running: string | null = null): ActionRunner => ({
        run,
        running,
        modal: null,
    });

    it("runs an action that the record shows from its key binding, and not one that's disabled", () => {
        const run = vi.fn();
        const { rerender } = render(
            <>
                <Listener />
                <RecordActions
                    items={[approve]}
                    states={{ approve: {} }}
                    resource={resource}
                    record={{ id: 7 }}
                    recordUrl="/admin/comments/7"
                    runner={runner(run)}
                    view="button"
                />
            </>,
        );
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(run).toHaveBeenCalledWith(
            approve,
            '/admin/comments/7/actions/approve',
            document.body,
            expect.anything(),
        );

        rerender(
            <>
                <Listener />
                <RecordActions
                    items={[approve]}
                    states={{ approve: { disabled: true } }}
                    resource={resource}
                    record={{ id: 7 }}
                    recordUrl="/admin/comments/7"
                    runner={runner(run)}
                    view="button"
                />
            </>,
        );
        fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(run).toHaveBeenCalledTimes(1);
    });
});
