import { router, usePage } from '@inertiajs/react';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useEffect, useId, useRef, useSyncExternalStore, type RefObject } from 'react';
import { isPanelUrl, pathOf } from '@/components/actions/action-trigger';
import { actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { useTranslator } from '@/lib/i18n';
import { isSafeUrl } from '@/lib/url';
import type { Action, RecordActionState } from '@/types';

/** A keyboard shortcut that the page offers while the component that declares it is mounted. */
export type KeyBinding = {
    /** What it runs, such as an action's name: the shortcut sheet lists it once, however many rows bind it. */
    id: string;
    /** What it does, as the shortcut sheet and the command palette name it. */
    label: string;
    /** Its keys in UI SDK's syntax, as the schema writes them: `mod+shift+p`, or several apart by spaces, `p mod+p`. */
    keys: string;
    /** Runs it. */
    run: () => void;
    /** Whether it may run now, such as an action that isn't running already. */
    isEnabled?: () => boolean;
    /** The element that declares it. Inside a table's row, it runs only while the focus is in that row. */
    scope?: RefObject<HTMLElement | null>;
    /** Whether it is the panel's own, such as the command palette's, rather than the page's. */
    isPanel?: boolean;
};

/** A binding as the page holds it: with the row it runs on, if any, once its element has mounted. */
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

/**
 * Turns the scope of a row's shortcuts on while the focus is in the row, as UI SDK's scopes are switched, so that a
 * table whose every row binds the same keys runs the focused row's.
 */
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

/**
 * Offers `bindings` on the page while the calling component is mounted, through UI SDK's shortcuts: a binding inside a
 * table's row runs while the focus is in that row, one that may not run now waits through `when`, and the single-key
 * bindings drop out of its keys while the user has turned them off. Each runs its latest `run`.
 */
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

/** Every binding that the page offers, in the order the components declared them. */
export function useRegisteredKeyBindings(): RegisteredKeyBinding[] {
    return useSyncExternalStore(subscribe, () => snapshot);
}

/** The bindings of the page's own, without the panel's, each once, though every row of a table declares its own. */
export function pageKeyBindings(bindings: RegisteredKeyBinding[]) {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

/**
 * The actions' shortcuts: each action that `states` shows and that declares key bindings runs as its trigger would,
 * opening its modal first or following its URL. Inside a table's row, they run on the row that holds the focus.
 */
export function useActionKeyBindings(
    actions: Action[],
    states: Record<string, RecordActionState>,
    run: (action: Action, trigger: HTMLElement | null) => void,
    running: string | undefined,
    scope?: RefObject<HTMLElement | null>,
) {
    const { panel } = usePage().props;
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

/** Opens a URL action's `url`, as its trigger's link would. */
function follow(action: Action, url: string, panelPath: string) {
    if (!isSafeUrl(url)) return;
    if (action.shouldOpenUrlInNewTab) window.open(url, '_blank', 'noopener,noreferrer');
    else if (builtinName(action) || isPanelUrl(url, panelPath)) router.visit(pathOf(url));
    else window.location.assign(url);
}

/** The element that has the focus, where it returns once a modal that a shortcut opened closes. */
function focused() {
    return document.activeElement instanceof HTMLElement ? document.activeElement : null;
}

/**
 * Whether the user's browser runs single-key shortcuts, such as `a`: a user who speaks to the page or types by
 * mistake turns them off (WCAG 2.1.4). It is a preference of the browser's user, as the theme is, which a logout keeps.
 */
const SINGLE_KEYS = 'halogen:single-key-shortcuts';
const preferenceListeners = new Set<() => void>();

function readSingleKeys() {
    try {
        return window.localStorage.getItem(SINGLE_KEYS) !== 'off';
    } catch {
        return true;
    }
}

function subscribeSingleKeys(listener: () => void) {
    preferenceListeners.add(listener);
    window.addEventListener('storage', listener);
    return () => {
        preferenceListeners.delete(listener);
        window.removeEventListener('storage', listener);
    };
}

/** Whether single-key shortcuts run, and the switch that turns them on or off. */
export function useSingleKeyShortcuts(): [boolean, (enabled: boolean) => void] {
    const enabled = useSyncExternalStore(subscribeSingleKeys, readSingleKeys);
    const set = (enabled: boolean) => {
        try {
            if (enabled) window.localStorage.removeItem(SINGLE_KEYS);
            else window.localStorage.setItem(SINGLE_KEYS, 'off');
        } catch {
            return;
        }
        for (const listener of preferenceListeners) listener();
    };
    return [enabled, set];
}

/** Whether `binding` presses one character key without ⌘, Ctrl or Alt, which the user may turn off. */
export function isSingleKey(binding: string) {
    const parts = binding.split('+');
    const key = parts.at(-1) ?? '';
    return !parts.includes('mod') && !parts.includes('alt') && !['enter', 'backspace', 'delete'].includes(key);
}

/** The bindings of `keys` that run: without its single-key ones while the user has turned them off. */
export function availableKeys(keys: string) {
    if (readSingleKeys()) return keys;
    return keys
        .split(' ')
        .filter((binding) => !isSingleKey(binding))
        .join(' ');
}
