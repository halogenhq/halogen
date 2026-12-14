import { trim, type ScreenSize } from '@halogenhq/core';
import { useCallback, useSyncExternalStore } from 'react';

/**
 * The media query of a window narrower than `breakpoint`, whose width core's preset emits as `--breakpoint-*`, or none
 * before the theme's CSS has loaded.
 */
function belowQuery(breakpoint: ScreenSize): string | undefined {
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    return width ? `(width < ${width})` : undefined;
}

/**
 * Whether the window is narrower than the theme's `breakpoint`, as Tailwind's `max-*` variants match, from the first
 * render on. Only a component that must switch with the window reads it, such as a popover that becomes a bottom sheet
 * on a phone; content follows its container through container queries instead.
 */
export function useIsBelow(breakpoint: ScreenSize): boolean {
    const subscribe = useCallback(
        (onChange: () => void) => {
            const query = belowQuery(breakpoint);
            if (!query) return () => {};
            const media = window.matchMedia(query);
            media.addEventListener('change', onChange);
            return () => media.removeEventListener('change', onChange);
        },
        [breakpoint],
    );
    return useSyncExternalStore(
        subscribe,
        () => {
            const query = belowQuery(breakpoint);
            return query ? window.matchMedia(query).matches : false;
        },
        () => false,
    );
}
