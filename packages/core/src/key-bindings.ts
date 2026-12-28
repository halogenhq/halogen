import { readJson, SINGLE_KEYS } from './user-storage';

// The page offers it while the component that declares it is mounted.
/** @internal */
export type KeyBinding = {
    // Such as an action's name. The shortcut sheet lists it once, however many components bind it.
    id: string;
    // As the shortcut sheet and the command palette name it.
    label: string;
    // In UI SDK's syntax, as the schema writes them: `mod+shift+p`, or several apart by spaces, `p mod+p`.
    keys: string;
    run: () => void;
    // Not while an action runs already, for example.
    isEnabled?: () => boolean;
    // It runs on the row that has the focus.
    onRow?: boolean;
    // The panel's own, such as the command palette's, rather than the page's.
    isPanel?: boolean;
};

/** @internal */
export function readSingleKeys() {
    return readJson(SINGLE_KEYS, 'text') !== 'off';
}

// One character key without ⌘, Ctrl or Alt.
/** @internal */
export function isSingleKey(binding: string) {
    const parts = binding.split('+');
    const key = parts.at(-1) ?? '';
    return !parts.includes('mod') && !parts.includes('alt') && !['enter', 'backspace', 'delete'].includes(key);
}

// Without the single-key ones while the user has turned them off.
/** @internal */
export function availableKeys(keys: string) {
    if (readSingleKeys()) return keys;
    return keys
        .split(' ')
        .filter((binding) => !isSingleKey(binding))
        .join(' ');
}
