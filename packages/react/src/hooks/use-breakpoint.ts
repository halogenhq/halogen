import { trim, type ScreenSize } from '@halogenhq/core';
import { useCallback, useSyncExternalStore } from 'react';

export type Breakpoint = ScreenSize | '2xl';

// The theme's breakpoints stay as its CSS sets them, so each is read once, into one media query list.
const below = new Map<Breakpoint, MediaQueryList>();

// Before the theme's CSS has loaded, a breakpoint has no width yet, and nothing is kept.
function mediaBelow(breakpoint: Breakpoint): MediaQueryList | undefined {
    const known = below.get(breakpoint);
    if (known) return known;
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    if (!width) return undefined;
    const media = window.matchMedia(`(width < ${width})`);
    below.set(breakpoint, media);
    return media;
}

// What `useIsBelow` reads, once, outside a component. Undefined while the breakpoint has no width.
export function isBelow(breakpoint: Breakpoint): boolean | undefined {
    return mediaBelow(breakpoint)?.matches;
}

// As Tailwind's `max-*` variants match, from the first render on. The server's markup is a wide window's, so a page
// that it rendered matches once it has hydrated. Only a component that must switch with the window reads it, such as a
// popover that becomes a bottom sheet on a phone; content follows its container instead.
export function useIsBelow(breakpoint: Breakpoint): boolean {
    const subscribe = useCallback(
        (onChange: () => void) => {
            let media = mediaBelow(breakpoint);
            // WebKit runs the bundle without waiting for the stylesheets of the document's head, so the first render
            // can come before the theme's: its breakpoint is read again as each stylesheet loads, until one sets it.
            const loaded = (event: Event) => {
                if (!(event.target instanceof HTMLLinkElement)) return;
                media = mediaBelow(breakpoint);
                if (!media) return;
                document.removeEventListener('load', loaded, true);
                media.addEventListener('change', onChange);
                onChange();
            };
            if (media) media.addEventListener('change', onChange);
            else document.addEventListener('load', loaded, true);
            return () => {
                document.removeEventListener('load', loaded, true);
                media?.removeEventListener('change', onChange);
            };
        },
        [breakpoint],
    );
    return useSyncExternalStore(
        subscribe,
        () => isBelow(breakpoint) ?? false,
        () => false,
    );
}
