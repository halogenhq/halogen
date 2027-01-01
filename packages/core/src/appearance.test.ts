// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { getAppearance, initializeAppearance, subscribeToAppearance, updateAppearance } from './appearance';

const root = document.documentElement;
const color = () => document.querySelector<HTMLMetaElement>('meta[name="theme-color"]')!.content;
let systemIsDark = false;
let systemChanged = () => {};

beforeEach(() => {
    vi.stubGlobal('matchMedia', (query: string) => ({
        matches: query.includes('dark') && systemIsDark,
        addEventListener: (_: string, listener: () => void) => {
            if (query.includes('dark')) systemChanged = listener;
        },
    }));
    document.head.innerHTML = '<meta name="theme-color" content="" data-light="white" data-dark="black">';
});

afterEach(() => {
    vi.unstubAllGlobals();
    systemIsDark = false;
    delete root.dataset.appearance;
});

it("starts from the page's appearance, or the system's while the page names none it knows", () => {
    root.dataset.appearance = 'dark';
    initializeAppearance();
    expect([getAppearance(), root.classList.contains('dark'), color()]).toEqual(['dark', true, 'black']);

    root.dataset.appearance = 'unknown';
    initializeAppearance();
    expect([getAppearance(), root.classList.contains('dark'), color()]).toEqual(['system', false, 'white']);
});

it('follows the system under System alone, and keeps its scheme in a cookie for the server', () => {
    initializeAppearance();
    systemIsDark = true;
    systemChanged();
    expect(root.classList.contains('dark')).toBe(true);
    expect(document.cookie).toContain('prefers_color_scheme=dark');

    updateAppearance('light');
    expect(root.classList.contains('dark')).toBe(false);
});

it('keeps a choice in the cookie of the starter kits, and tells its listeners until they leave', () => {
    const listener = vi.fn();
    const leave = subscribeToAppearance(listener);
    updateAppearance('dark');
    expect(document.cookie).toContain('appearance=dark');
    expect(listener).toHaveBeenCalledOnce();
    leave();
    updateAppearance('system');
    expect(listener).toHaveBeenCalledOnce();
});
