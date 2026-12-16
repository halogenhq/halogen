import { trim, type ScreenSize } from '@halogenhq/core';
import { useCallback, useSyncExternalStore } from 'react';

// The theme's breakpoints stay as its CSS sets them, so each is read once, into one media query list.
const below = new Map<ScreenSize, MediaQueryList>();

// Before the theme's CSS has loaded, a breakpoint has no width yet, and nothing is kept.
function mediaBelow(breakpoint: ScreenSize): MediaQueryList | undefined {
    const known = below.get(breakpoint);
    if (known) return known;
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    if (!width) return undefined;
    const media = window.matchMedia(`(width < ${width})`);
    below.set(breakpoint, media);
    return media;
}

// As Tailwind's `max-*` variants match, from the first render on. The server's markup is a wide window's, so a page
// that it rendered matches once it has hydrated. Only a component that must switch with the window reads it, such as a
// popover that becomes a bottom sheet on a phone; content follows its container instead.
export function useIsBelow(breakpoint: ScreenSize): boolean {
    const subscribe = useCallback(
        (onChange: () => void) => {
            const media = mediaBelow(breakpoint);
            media?.addEventListener('change', onChange);
            return () => media?.removeEventListener('change', onChange);
        },
        [breakpoint],
    );
    return useSyncExternalStore(
        subscribe,
        () => mediaBelow(breakpoint)?.matches ?? false,
        () => false,
    );
}
