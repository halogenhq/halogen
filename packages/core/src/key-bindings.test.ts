// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import {
    availableKeys,
    type KeyBinding,
    pageKeyBindings,
    paletteKeys,
    readSingleKeys,
    subscribeToSingleKeys,
    writeSingleKeys,
} from './key-bindings';

afterEach(() => window.localStorage.clear());

it('keeps single-key shortcuts off until the user turns them on, and tells this tab and the others', () => {
    const listener = vi.fn();
    const leave = subscribeToSingleKeys(listener);
    writeSingleKeys(false);
    expect([readSingleKeys(), availableKeys('p mod+p')]).toEqual([false, 'mod+p']);
    writeSingleKeys(true);
    expect([readSingleKeys(), availableKeys('p mod+p')]).toEqual([true, 'p mod+p']);
    expect(window.localStorage).toHaveLength(0);
    window.dispatchEvent(new StorageEvent('storage'));
    expect(listener).toHaveBeenCalledTimes(3);
    leave();
    writeSingleKeys(false);
    window.dispatchEvent(new StorageEvent('storage'));
    expect(listener).toHaveBeenCalledTimes(3);
});

it("lists the page's bindings once each, without the panel's own", () => {
    const binding = (id: string, isPanel?: boolean): KeyBinding => ({
        id,
        label: id,
        keys: id,
        run: () => {},
        isPanel,
    });
    const [edit, palette, again] = [binding('edit'), binding('palette', true), binding('edit')];
    expect(pageKeyBindings([edit, palette, again])).toEqual([edit]);
});

it("opens the palette with the global search's keys, or ⌘K in a panel without one", () => {
    expect(paletteKeys({ globalSearch: { keyBindings: 'mod+j' } } as Parameters<typeof paletteKeys>[0])).toBe('mod+j');
    expect(paletteKeys({})).toBe('mod+k');
});
