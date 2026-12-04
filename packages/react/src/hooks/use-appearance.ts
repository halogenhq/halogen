import { useSyncExternalStore } from 'react';

/** The user menu's theme choice. */
export type Appearance = 'light' | 'dark' | 'system';

/**
 * The cookie that keeps the choice, which the server reads to render the first page in its theme (D30). It is the
 * Laravel starter kits' cookie, so that the panel and an application built on one share the choice.
 */
const COOKIE = 'appearance';
/**
 * The cookie of the system's color scheme, `dark` or `light`, which the server reads for the System choice where the
 * browser sends no client hint, as Firefox and Safari don't, so that the next first paint is in the scheme too.
 */
const SCHEME_COOKIE = 'prefers_color_scheme';
const YEAR = 60 * 60 * 24 * 365;

const listeners = new Set<() => void>();
let current: Appearance = 'system';

const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)');

const isAppearance = (value: unknown): value is Appearance =>
    value === 'light' || value === 'dark' || value === 'system';

function setCookie(name: string, value: string) {
    document.cookie = `${name}=${value}; path=/; max-age=${YEAR}; samesite=lax`;
}

/**
 * Puts the page in the current theme, System following the system's color scheme, with the browser's chrome in the
 * panel's theme color of it, and keeps the system's scheme for the server.
 */
function apply() {
    const system = systemDark().matches;
    const dark = current === 'dark' || (current === 'system' && system);
    document.documentElement.classList.toggle('dark', dark);
    setCookie(SCHEME_COOKIE, system ? 'dark' : 'light');
    const themeColor = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    const color = themeColor && (dark ? themeColor.dataset.dark : themeColor.dataset.light);
    if (themeColor && color) themeColor.content = color;
}

/**
 * Starts from the choice that the server rendered the page in, the cookie's or the panel's default, and keeps the page
 * in its theme, before the first render. The server already rendered the page dark or light, unless it couldn't tell
 * the system's color scheme, as on a first visit without a client hint.
 */
export function initializeAppearance() {
    const rendered = document.documentElement.dataset.appearance;
    current = isAppearance(rendered) ? rendered : 'system';
    apply();
    systemDark().addEventListener('change', apply);
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

function updateAppearance(appearance: Appearance) {
    current = appearance;
    setCookie(COOKIE, appearance);
    apply();
    listeners.forEach((listener) => listener());
}

/** The theme choice, and the function that changes it and keeps it in its cookie. */
export function useAppearance() {
    const appearance = useSyncExternalStore(subscribe, () => current);

    return { appearance, updateAppearance };
}
