import {
    builtinName,
    isPanelUrl,
    isSafeUrl,
    pathOf,
    readJson,
    removeStorage,
    SINGLE_KEYS,
    writeJson,
    type Action,
    type RecordActionState,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useEffect, useId, useRef, useSyncExternalStore, type RefObject } from 'react';
import { actionLabel } from '@/components/actions/builtin-actions';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The page offers it while the component that declares it is mounted.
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

const registered = new Map<string, KeyBinding[]>();
const listeners = new Set<() => void>();
const none: KeyBinding[] = [];
let snapshot = none;

function publish() {
    snapshot = [...registered.values()].flat();
    for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

// The single-key bindings drop out of a binding's keys while the user has turned them off. Each runs its latest `run`.
export function useKeyBindings(bindings: KeyBinding[]) {
    const id = useId();
    const latest = useRef(bindings);
    useEffect(() => {
        latest.current = bindings;
    });
    const signature = JSON.stringify(
        bindings.map(({ id, label, keys, onRow, isPanel }) => [id, label, keys, onRow, isPanel]),
    );
    useEffect(() => {
        const held = latest.current.map((binding, index) => ({
            ...binding,
            run: () => latest.current[index]?.run(),
            isEnabled: () => latest.current[index]?.isEnabled?.() ?? true,
        }));
        const unregister = held.map((binding) =>
            // The keys are read on each press, so that the single-key preference applies at once.
            shortcuts.register(() => availableKeys(binding.keys), binding.run, {
                description: binding.label,
                when: binding.isEnabled,
            }),
        );
        registered.set(id, held);
        publish();
        return () => {
            for (const off of unregister) off();
            registered.delete(id);
            publish();
        };
    }, [id, signature]);
}

// In the order that the components declared them.
export function useRegisteredKeyBindings(): KeyBinding[] {
    return useSyncExternalStore(
        subscribe,
        () => snapshot,
        () => none,
    );
}

// Each once, though two of a page's lists may declare the same action.
export function pageKeyBindings(bindings: KeyBinding[]) {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

export type ActionRun = {
    // By the action's name. One without a state isn't shown.
    states: Record<string, RecordActionState>;
    run: (action: Action, trigger: HTMLElement | null) => void;
    running: string | undefined;
};

export function useActionKeyBindings(actions: Action[], shown: ActionRun) {
    const bindingOf = useActionBinding(() => shown);
    useKeyBindings(actions.filter((action) => shown.states[action.name] && action.keyBindings).map(bindingOf));
}

// `list` is the `data-halogen-table` that holds the rows, each with its record's key in `data-record-row`. One binding
// for each action serves them all, and runs what `runOn` gives for the row that has the focus.
export function useRowKeyBindings(
    actions: Action[],
    list: RefObject<HTMLElement | null>,
    runOn: (key: string) => ActionRun | null,
) {
    const bindingOf = useActionBinding(() => {
        const row = document.activeElement?.closest<HTMLElement>('[data-record-row]');
        return row && row.closest('[data-halogen-table]') === list.current ? runOn(row.dataset.recordRow!) : null;
    });
    useKeyBindings(
        actions.filter((action) => action.keyBindings).map((action) => ({ ...bindingOf(action), onRow: true })),
    );
}

// An action runs as its trigger would, opening its modal first or following its URL.
function useActionBinding(shown: () => ActionRun | null) {
    const panel = usePanel();
    const t = useTranslator();
    return (action: Action): KeyBinding => ({
        id: action.name,
        label: actionLabel(action, t),
        keys: action.keyBindings ?? '',
        isEnabled: () => {
            const on = shown();
            const state = on?.states[action.name];
            return !!state && !state.disabled && on?.running !== action.name;
        },
        run: () => {
            const on = shown();
            const url = on?.states[action.name]?.url;
            if (url && !action.inModal) follow(action, url, panel.path);
            else on?.run(action, focused());
        },
    });
}

// As the action's trigger would, as a link.
function follow(action: Action, url: string, panelPath: string) {
    if (!isSafeUrl(url)) return;
    if (action.openUrlInNewTab) window.open(url, '_blank', 'noopener,noreferrer');
    else if (builtinName(action) || isPanelUrl(url, panelPath)) router.visit(pathOf(url));
    else window.location.assign(url);
}

// The focus returns to it once a modal that a shortcut opened closes.
function focused() {
    return document.activeElement instanceof HTMLElement ? document.activeElement : null;
}

// A user who speaks to the page or types by mistake turns the single-key shortcuts off (WCAG 2.1.4). It is a preference
// of the browser's user, as the theme is, which a logout keeps.
const preferenceListeners = new Set<() => void>();

function readSingleKeys() {
    return readJson(SINGLE_KEYS, 'text') !== 'off';
}

function subscribeSingleKeys(listener: () => void) {
    preferenceListeners.add(listener);
    window.addEventListener('storage', listener);
    return () => {
        preferenceListeners.delete(listener);
        window.removeEventListener('storage', listener);
    };
}

export function useSingleKeyShortcuts(): [boolean, (enabled: boolean) => void] {
    const enabled = useSyncExternalStore(subscribeSingleKeys, readSingleKeys, () => true);
    const set = (enabled: boolean) => {
        if (enabled) removeStorage(SINGLE_KEYS);
        else writeJson(SINGLE_KEYS, 'off', 'text');
        for (const listener of preferenceListeners) listener();
    };
    return [enabled, set];
}

// One character key without ⌘, Ctrl or Alt.
export function isSingleKey(binding: string) {
    const parts = binding.split('+');
    const key = parts.at(-1) ?? '';
    return !parts.includes('mod') && !parts.includes('alt') && !['enter', 'backspace', 'delete'].includes(key);
}

// Without the single-key ones while the user has turned them off.
export function availableKeys(keys: string) {
    if (readSingleKeys()) return keys;
    return keys
        .split(' ')
        .filter((binding) => !isSingleKey(binding))
        .join(' ');
}
