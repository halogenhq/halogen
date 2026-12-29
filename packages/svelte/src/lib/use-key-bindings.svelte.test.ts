// @vitest-environment jsdom
import { isSingleKey, availableKeys } from '@halogenhq/core';
import { matchesShortcut } from '@ui-sdk/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { fireEvent } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useKeyBindings, useSingleKeyShortcuts } from '@/lib/use-key-bindings.svelte';
import { run } from '@/test/render';

beforeEach(() => setPlatform('other'));

afterEach(() => void window.localStorage.clear());

const bind = (keys: string, onRun: () => void) =>
    run(() => useKeyBindings(() => [{ id: keys, label: keys, keys, run: onRun }]));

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
    it('runs a binding, a single key outside a field only, and one with Ctrl in a field too', async () => {
        const approve = vi.fn();
        const save = vi.fn();
        bind('a', approve);
        const { unmount } = bind('mod+s', save);
        document.body.append(Object.assign(document.createElement('input'), { ariaLabel: 'Title' }));

        await fireEvent.keyDown(document.body, { key: 'a', code: 'KeyA' });
        expect(approve).toHaveBeenCalledTimes(1);
        const field = document.querySelector('input')!;
        await fireEvent.keyDown(field, { key: 'a', code: 'KeyA' });
        expect(approve).toHaveBeenCalledTimes(1);
        await fireEvent.keyDown(field, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(save).toHaveBeenCalledTimes(1);

        unmount();
        await fireEvent.keyDown(field, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(save).toHaveBeenCalledTimes(1);
    });

    it('takes mod as ⌘ on Apple devices and Ctrl elsewhere', async () => {
        const save = vi.fn();
        bind('mod+s', save);
        setPlatform('apple');
        await fireEvent.keyDown(document.body, { key: 's', code: 'KeyS', ctrlKey: true });
        expect(save).not.toHaveBeenCalled();
        await fireEvent.keyDown(document.body, { key: 's', code: 'KeyS', metaKey: true });
        expect(save).toHaveBeenCalledTimes(1);
    });

    it('stops its single keys once the user turns them off', async () => {
        const publish = vi.fn();
        bind('p mod+shift+p', publish);
        const { result: singleKeys } = run(() => useSingleKeyShortcuts());
        await fireEvent.keyDown(document.body, { key: 'p', code: 'KeyP' });
        await fireEvent.keyDown(document.body, { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(2);

        singleKeys.current = false;
        expect(window.localStorage.getItem('halogen:single-key-shortcuts')).toBe('off');
        expect(availableKeys('p mod+shift+p')).toBe('mod+shift+p');
        await fireEvent.keyDown(document.body, { key: 'p', code: 'KeyP' });
        await fireEvent.keyDown(document.body, { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(publish).toHaveBeenCalledTimes(3);
    });
});
