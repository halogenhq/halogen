// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { actionKeyBinding, type ActionRun, focusedRow, headerKeyBindings } from './action-key-binding';
import type { Action, RecordActionState } from './contract.gen';
import type { MessageKey } from './i18n';

const t = (key: MessageKey) => key;
const publish: Action = { name: 'publish', label: 'Publish', requiresConfirmation: false, keyBindings: 'p' };

afterEach(() => {
    vi.restoreAllMocks();
    document.body.innerHTML = '';
});

const bind = (action: Action, shown: ActionRun | null) =>
    actionKeyBinding(
        action,
        () => shown,
        () => '/admin',
        t,
    );

const showing = (state: RecordActionState, running?: string) => ({
    states: { publish: state },
    run: vi.fn<ActionRun['run']>(),
    running,
});

describe("an action's key binding", () => {
    it('is off while the action is hidden, disabled, running or on no record', () => {
        const isEnabled = (shown: ActionRun | null) => bind(publish, shown).isEnabled!();
        expect(isEnabled(showing({}))).toBe(true);
        expect(isEnabled(showing({}, 'archive'))).toBe(true);
        expect(isEnabled(showing({}, 'publish'))).toBe(false);
        expect(isEnabled(showing({ disabled: true }))).toBe(false);
        expect(isEnabled({ ...showing({}), states: {} })).toBe(false);
        expect(isEnabled(null)).toBe(false);
    });

    it('runs the action from the element that has the focus', () => {
        document.body.innerHTML = '<button></button>';
        document.querySelector('button')!.focus();
        const shown = showing({});
        const binding = bind(publish, shown);
        expect([binding.id, binding.label, binding.keys]).toEqual(['publish', 'Publish', 'p']);
        binding.run();
        expect(shown.run).toHaveBeenCalledExactlyOnceWith(publish, document.querySelector('button'));
    });

    it("follows the action's URL as its link would, in the panel, in a new tab or not at all", () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const open = vi.spyOn(window, 'open').mockReturnValue(null);
        const shown = showing({ url: '/admin/posts/1' });
        bind(publish, shown).run();
        expect(visit).toHaveBeenCalledExactlyOnceWith('/admin/posts/1');

        bind({ ...publish, openUrlInNewTab: true }, showing({ url: 'https://example.com' })).run();
        expect(open).toHaveBeenCalledExactlyOnceWith('https://example.com', '_blank', 'noopener,noreferrer');

        bind({ ...publish, openUrlInNewTab: true }, showing({ url: 'javascript:alert(1)' })).run();
        expect(open).toHaveBeenCalledOnce();

        bind({ ...publish, inModal: true }, shown).run();
        expect(shown.run).toHaveBeenCalledOnce();
        expect(visit).toHaveBeenCalledOnce();
    });
});

it("binds each action that a header shows by its button's label, with a shortcut or without", () => {
    const actions = [
        publish,
        { ...publish, name: 'sync', label: 'Sync', keyBindings: undefined },
        { ...publish, name: 'archive' },
    ];
    const shown = { ...showing({ label: 'Publish now' }), states: { publish: { label: 'Publish now' }, sync: {} } };
    const bindings = headerKeyBindings(
        actions,
        () => shown,
        () => '/admin',
        t,
    );
    expect(bindings.map(({ id, label, keys }) => [id, label, keys])).toEqual([
        ['publish', 'Publish now', 'p'],
        ['header:sync', 'Sync', ''],
    ]);
    bindings[1].run();
    expect(shown.run.mock.calls[0][0].name).toBe('sync');
});

describe('focusedRow', () => {
    it('names the row of the list itself that holds the focus, never one of a list inside it', () => {
        document.body.innerHTML = `
            <div data-halogen-table id="outer"><div data-record-row="1"><button id="a"></button>
                <div data-halogen-table id="inner"><div data-record-row="2"><button id="b"></button></div></div>
            </div></div>`;
        const at = (id: string) => document.getElementById(id)!;
        at('a').focus();
        expect([focusedRow(at('outer')), focusedRow(at('inner')), focusedRow(null)]).toEqual([
            '1',
            undefined,
            undefined,
        ]);
        at('b').focus();
        expect([focusedRow(at('outer')), focusedRow(at('inner'))]).toEqual([undefined, '2']);
    });
});
