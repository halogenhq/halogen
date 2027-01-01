import type { Panel } from './contract.gen';
import { readJson, removeStorage, SINGLE_KEYS, writeJson } from './user-storage';

// The page offers it while the component that declares it is mounted.
/** @internal */
export type KeyBinding = {
    // Such as an action's name. The shortcut sheet lists it once, however many components bind it.
    id: string;
    // As the shortcut sheet and the command palette name it.
    label: string;
    // In UI SDK's syntax, as the schema writes them: `mod+shift+p`, or several apart by spaces, `p mod+p`. Empty for what
    // the command palette runs without a shortcut.
    keys: string;
    run: () => void;
    // Not while an action runs already, for example.
    isEnabled?: () => boolean;
    // It runs on the row that has the focus.
    onRow?: boolean;
    // The panel's own, such as the command palette's, rather than the page's.
    isPanel?: boolean;
};

// A user who speaks to the page or types by mistake turns the single-key shortcuts off (WCAG 2.1.4). It is a preference
// of the browser's user, as the theme is, which a logout keeps.
/** @internal */
export function readSingleKeys(): boolean {
    return readJson(SINGLE_KEYS, 'text') !== 'off';
}

const listeners = new Set<() => void>();

// Called as this tab or another one of the browser turns them on or off.
/** @internal */
export function subscribeToSingleKeys(listener: () => void): () => void {
    listeners.add(listener);
    window.addEventListener('storage', listener);
    return () => {
        listeners.delete(listener);
        window.removeEventListener('storage', listener);
    };
}

/** @internal */
export function writeSingleKeys(enabled: boolean): void {
    if (enabled) removeStorage(SINGLE_KEYS);
    else writeJson(SINGLE_KEYS, 'off', 'text');
    for (const listener of listeners) listener();
}

// One character key without ⌘, Ctrl or Alt.
/** @internal */
export function isSingleKey(binding: string) {
    const parts = binding.split('+');
    const key = parts.at(-1) ?? '';
    return !parts.includes('mod') && !parts.includes('alt') && !['enter', 'backspace', 'delete'].includes(key);
}

// The keys without the single-key ones while the user has turned them off.
/** @internal */
export function availableKeys(keys: string) {
    if (readSingleKeys()) return keys;
    return keys
        .split(' ')
        .filter((binding) => !isSingleKey(binding))
        .join(' ');
}

// The page's, each once, though two of its lists may declare the same action.
/** @internal */
export function pageKeyBindings(bindings: KeyBinding[]): KeyBinding[] {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

// The command palette's, each apart by a space: the global search's key bindings, or ⌘K or Ctrl+K in a panel without one.
/** @internal */
export function paletteKeys(panel: Pick<Panel, 'globalSearch'>): string {
    return panel.globalSearch?.keyBindings || 'mod+k';
}
