import { isPrinting, watchPrint } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

// The server reads the cookie to render the first page in its theme. It is the Laravel starter kits' cookie, so that
// the panel and an application built on one share the choice.
const COOKIE = 'appearance';
// The system's color scheme, `dark` or `light`, which the server reads for the System choice where the browser sends no
// client hint, as Firefox and Safari don't.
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

// The browser's chrome takes the panel's theme color.
function apply() {
    const system = systemDark().matches;
    const dark = !isPrinting() && (current === 'dark' || (current === 'system' && system));
    document.documentElement.classList.toggle('dark', dark);
    setCookie(SCHEME_COOKIE, system ? 'dark' : 'light');
    const themeColor = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    const color = themeColor && (dark ? themeColor.dataset.dark : themeColor.dataset.light);
    if (themeColor && color) themeColor.content = color;
}

// Runs before the first render. The server already rendered the page dark or light, unless it couldn't tell the
// system's color scheme, as on a first visit without a client hint.
export function initializeAppearance() {
    const rendered = document.documentElement.dataset.appearance;
    current = isAppearance(rendered) ? rendered : 'system';
    apply();
    systemDark().addEventListener('change', apply);
    watchPrint(apply);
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

export function useAppearance() {
    const appearance = useSyncExternalStore(
        subscribe,
        () => current,
        () => 'system' as const,
    );

    return { appearance, updateAppearance };
}
