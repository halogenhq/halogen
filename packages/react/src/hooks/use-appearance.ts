import { useSyncExternalStore } from 'react';

/** The user menu's theme choice. */
export type Appearance = 'light' | 'dark' | 'system';

/**
 * The cookie that keeps the choice, which the server reads to render the first page in its theme (D30). It is the
 * Laravel starter kits' cookie, so that the panel and an application built on one share the choice.
 */
const COOKIE = 'appearance';
const YEAR = 60 * 60 * 24 * 365;

const listeners = new Set<() => void>();
let current: Appearance = 'system';

const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)');

function stored(): Appearance {
    const value = document.cookie
        .split('; ')
        .find((cookie) => cookie.startsWith(`${COOKIE}=`))
        ?.slice(COOKIE.length + 1);
    return value === 'light' || value === 'dark' ? value : 'system';
}

/** Puts the page in the current theme: System follows the system's color scheme. */
function apply() {
    const dark = current === 'dark' || (current === 'system' && systemDark().matches);
    document.documentElement.classList.toggle('dark', dark);
}

/**
 * Reads the choice from its cookie and keeps the page in its theme, before the first render. The server already
 * rendered the page dark or light, unless it couldn't tell what the system's color scheme is.
 */
export function initializeAppearance() {
    current = stored();
    apply();
    systemDark().addEventListener('change', apply);
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

function updateAppearance(appearance: Appearance) {
    current = appearance;
    document.cookie = `${COOKIE}=${appearance}; path=/; max-age=${YEAR}; samesite=lax`;
    apply();
    listeners.forEach((listener) => listener());
}

/** The theme choice, and the function that changes it and keeps it in its cookie. */
export function useAppearance() {
    const appearance = useSyncExternalStore(subscribe, () => current);

    return { appearance, updateAppearance };
}
