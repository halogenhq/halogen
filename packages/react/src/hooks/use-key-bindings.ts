import {
    isSafeUrl,
    readJson,
    removeStorage,
    SINGLE_KEYS,
    writeJson,
    type Action,
    type RecordActionState,
    isPanelUrl,
    pathOf,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useEffect, useId, useRef, useSyncExternalStore, type RefObject } from 'react';
import { actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The page offers it while the component that declares it is mounted.
export type KeyBinding = {
    // Such as an action's name. The shortcut sheet lists it once, however many rows bind it.
    id: string;
    // As the shortcut sheet and the command palette name it.
    label: string;
    // In UI SDK's syntax, as the schema writes them: `mod+shift+p`, or several apart by spaces, `p mod+p`.
    keys: string;
    run: () => void;
    // Not while an action runs already, for example.
    isEnabled?: () => boolean;
    // Inside a table's row, the binding runs only while the focus is in that row.
    scope?: RefObject<HTMLElement | null>;
    // The panel's own, such as the command palette's, rather than the page's.
    isPanel?: boolean;
};

// `row` is the one that the binding runs on, once its element has mounted.
export type RegisteredKeyBinding = KeyBinding & { row: Element | null };

const registered = new Map<string, RegisteredKeyBinding[]>();
const listeners = new Set<() => void>();
let snapshot: RegisteredKeyBinding[] = [];

function publish() {
    snapshot = [...registered.values()].flat();
    for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

// A table whose every row binds the same keys then runs the focused row's.
function followFocus(row: Element, scope: string) {
    const enter = () => shortcuts.setScope(scope, true);
    const leave = (event: Event) =>
        shortcuts.setScope(scope, row.contains((event as FocusEvent).relatedTarget as Node | null));
    row.addEventListener('focusin', enter);
    row.addEventListener('focusout', leave);
    shortcuts.setScope(scope, row.contains(document.activeElement));
    return () => {
        row.removeEventListener('focusin', enter);
        row.removeEventListener('focusout', leave);
        shortcuts.setScope(scope, false);
    };
}

// The single-key bindings drop out of a binding's keys while the user has turned them off. Each runs its latest `run`.
export function useKeyBindings(bindings: KeyBinding[]) {
    const id = useId();
    const latest = useRef(bindings);
    useEffect(() => {
        latest.current = bindings;
    });
    const signature = JSON.stringify(bindings.map(({ id, label, keys, isPanel }) => [id, label, keys, isPanel]));
    useEffect(() => {
        // A scope for each row that a binding is in.
        const scopes = new Map<Element, string>();
        const held = latest.current.map((binding, index) => {
            const row = binding.scope?.current?.closest('tr[data-record-row]') ?? null;
            if (row && !scopes.has(row)) scopes.set(row, `halogen:row:${id}:${scopes.size}`);
            return {
                ...binding,
                run: () => latest.current[index]?.run(),
                isEnabled: () => latest.current[index]?.isEnabled?.() ?? true,
                row,
            };
        });
        const unregister = held.map((binding) =>
            // The keys are read on each press, so that the single-key preference applies at once.
            shortcuts.register(() => availableKeys(binding.keys), binding.run, {
                description: binding.label,
                scope: binding.row ? scopes.get(binding.row) : undefined,
                when: binding.isEnabled,
            }),
        );
        const unfollow = [...scopes].map(([row, scope]) => followFocus(row, scope));
        registered.set(id, held);
        publish();
        return () => {
            for (const off of [...unregister, ...unfollow]) off();
            registered.delete(id);
            publish();
        };
    }, [id, signature]);
}

// In the order that the components declared them.
export function useRegisteredKeyBindings(): RegisteredKeyBinding[] {
    return useSyncExternalStore(subscribe, () => snapshot);
}

// Each once, though every row of a table declares its own.
export function pageKeyBindings(bindings: RegisteredKeyBinding[]) {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

// Each action runs as its trigger would, opening its modal first or following its URL.
export function useActionKeyBindings(
    actions: Action[],
    states: Record<string, RecordActionState>,
    run: (action: Action, trigger: HTMLElement | null) => void,
    running: string | undefined,
    scope?: RefObject<HTMLElement | null>,
) {
    const panel = usePanel();
    const t = useTranslator();
    useKeyBindings(
        actions
            .filter((action) => states[action.name] && action.keyBindings)
            .map((action) => ({
                id: action.name,
                label: actionLabel(action, t),
                keys: action.keyBindings ?? '',
                scope,
                isEnabled: () => !states[action.name]?.disabled && running !== action.name,
                run: () => {
                    const url = states[action.name]?.url;
                    if (url && !action.inModal) follow(action, url, panel.path);
                    else run(action, focused());
                },
            })),
    );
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
    const enabled = useSyncExternalStore(subscribeSingleKeys, readSingleKeys);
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
