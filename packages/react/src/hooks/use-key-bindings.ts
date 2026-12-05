import { router, usePage } from '@inertiajs/react';
import { useEffect, useId, useRef, useSyncExternalStore, type RefObject } from 'react';
import { createKeybindingsHandler } from 'tinykeys';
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
    /** Its bindings, as the schema writes them: `mod+shift+p`, `a`. */
    keys: string[];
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

/** Offers `bindings` on the page while the calling component is mounted. Each runs its latest `run`. */
export function useKeyBindings(bindings: KeyBinding[]) {
    const id = useId();
    const latest = useRef(bindings);
    useEffect(() => {
        latest.current = bindings;
    });
    const signature = JSON.stringify(bindings.map(({ id, label, keys, isPanel }) => [id, label, keys, isPanel]));
    useEffect(() => {
        registered.set(
            id,
            latest.current.map((binding, index) => ({
                ...binding,
                run: () => latest.current[index]?.run(),
                isEnabled: () => latest.current[index]?.isEnabled?.() ?? true,
                row: binding.scope?.current?.closest('tr[data-record-row]') ?? null,
            })),
        );
        publish();
        return () => {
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
            .filter((action) => states[action.name] && action.keyBindings?.length)
            .map((action) => ({
                id: action.name,
                label: actionLabel(action, t),
                keys: action.keyBindings ?? [],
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

/** The modifiers and the key of a binding, such as `['mod', 'shift', 'p']`. */
export function keyParts(binding: string) {
    const parts = binding.split('+');
    return { modifiers: new Set(parts.slice(0, -1)), key: parts.at(-1) ?? '' };
}

/** Whether `binding` presses one character key without ⌘, Ctrl or Alt, which the user may turn off. */
export function isSingleKey(binding: string) {
    const { modifiers, key } = keyParts(binding);
    return !modifiers.has('mod') && !modifiers.has('alt') && !['enter', 'backspace', 'del'].includes(key);
}

/** The keys that `KeyboardEvent.key` names, which tinykeys compares without case. */
const NAMED_KEYS: Record<string, string> = { enter: 'enter', backspace: 'backspace', del: 'delete' };
/** The places on the keyboard of the punctuation keys, as `KeyboardEvent.code` names them. */
const KEY_CODES: Record<string, string> = { ',': 'comma', '.': 'period', '/': 'slash' };

/**
 * `binding` in tinykeys' syntax, such as `$mod+Shift+p`. A key that Shift or Alt types as another character, such as
 * ⌥S typing `ß` on a Mac, is matched by its place on the keyboard, `KeyboardEvent.code`, through tinykeys' regular
 * expressions, which ignore case. Shift with `/` is `?`, wherever the layout puts it.
 */
export function tinykeysBinding(binding: string) {
    const { modifiers, key } = keyParts(binding);
    const shift = modifiers.has('shift');
    const alt = modifiers.has('alt');
    const held = (modifiers.has('mod') ? '$mod+' : '') + (alt ? 'Alt+' : '') + (shift ? 'Shift+' : '');
    let name = NAMED_KEYS[key] ?? key;
    if (key === '/' && shift && !alt) name = '?';
    else if (/^[a-z]$/.test(key) && alt) name = `(key${key})`;
    else if (/^\d$/.test(key) && (shift || alt)) name = `(digit${key})`;
    else if (KEY_CODES[key] && (shift || alt)) name = `(${KEY_CODES[key]})`;
    return held + name;
}

/**
 * Whether a key press is the page's own rather than a shortcut: one held down, one that composes a character, one
 * inside a dialog or a menu, which take their keys, and one without ⌘, Ctrl or Alt in a field, which types it.
 */
function isIgnored(event: KeyboardEvent) {
    if (event.repeat || event.isComposing || event.defaultPrevented) return true;
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest('[role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"]')) return true;
    const isField = target?.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])');
    return !!isField && !(event.metaKey || event.ctrlKey || event.altKey);
}

/**
 * Listens for the page's shortcuts, once for the panel's layout: a press runs the first binding of its keys that may run
 * now, that of the row which holds the focus for a row's action, and leaves the browser's own shortcut alone otherwise.
 */
export function useKeyBindingListener() {
    const bindings = useRegisteredKeyBindings();
    const [singleKeys] = useSingleKeyShortcuts();
    useEffect(() => {
        const byKeys = new Map<string, RegisteredKeyBinding[]>();
        for (const binding of bindings) {
            for (const keys of binding.keys) {
                if (!singleKeys && isSingleKey(keys)) continue;
                const pattern = tinykeysBinding(keys);
                byKeys.set(pattern, [...(byKeys.get(pattern) ?? []), binding]);
            }
        }
        const handlers = Object.fromEntries(
            [...byKeys].map(([pattern, candidates]) => [
                pattern,
                (event: KeyboardEvent) => {
                    const binding = candidates.find(
                        (candidate) =>
                            (!candidate.row || candidate.row.contains(document.activeElement)) &&
                            (candidate.isEnabled?.() ?? true),
                    );
                    if (!binding) return;
                    event.preventDefault();
                    binding.run();
                },
            ]),
        );
        const handler = createKeybindingsHandler(handlers, { ignore: isIgnored });
        window.addEventListener('keydown', handler);
        return () => window.removeEventListener('keydown', handler);
    }, [bindings, singleKeys]);
}
