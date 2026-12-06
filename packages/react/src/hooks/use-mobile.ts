import type { Breakpoint } from '@halogenhq/core';
import { useCallback, useSyncExternalStore } from 'react';

/** Tailwind's breakpoints, which `Breakpoint` names. */
const BREAKPOINTS: Record<Breakpoint, string> = { sm: '40rem', md: '48rem', lg: '64rem', xl: '80rem' };

/**
 * Whether the window is narrower than `breakpoint`, as Tailwind's `max-*` variants match, from the first render on, so
 * that a layout that differs below it never shows the other one first.
 */
export function useIsMobile(breakpoint: Breakpoint) {
    const query = `(width < ${BREAKPOINTS[breakpoint]})`;
    const subscribe = useCallback(
        (onChange: () => void) => {
            const media = window.matchMedia(query);
            media.addEventListener('change', onChange);
            return () => media.removeEventListener('change', onChange);
        },
        [query],
    );
    return useSyncExternalStore(subscribe, () => window.matchMedia(query).matches);
}
