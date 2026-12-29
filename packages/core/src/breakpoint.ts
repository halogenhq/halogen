import type { ScreenSize } from './contract.gen';
import { trim } from './whitespace';

/** @internal */
export type Breakpoint = ScreenSize | '2xl';

// The theme's breakpoints stay as its CSS sets them, so each is read once, into one media query list.
const below = new Map<Breakpoint, MediaQueryList>();

// Before the theme's CSS has loaded, a breakpoint has no width yet, and nothing is kept.
/** @internal */
export function mediaBelow(breakpoint: Breakpoint): MediaQueryList | undefined {
    const known = below.get(breakpoint);
    if (known) return known;
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    if (!width) return undefined;
    const media = window.matchMedia(`(width < ${width})`);
    below.set(breakpoint, media);
    return media;
}
