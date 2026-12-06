import type { Width } from '@halogenhq/core';

/** The classes of each modal width, which override the dialog's and the sheet's own from the `sm` breakpoint up. */
const WIDTHS: Record<Width, string> = {
    sm: 'sm:max-w-sm!',
    md: 'sm:max-w-md!',
    lg: 'sm:max-w-lg!',
    xl: 'sm:max-w-xl!',
    '2xl': 'sm:max-w-2xl!',
    '3xl': 'sm:max-w-3xl!',
    '4xl': 'sm:max-w-4xl!',
    '5xl': 'sm:max-w-5xl!',
    '6xl': 'sm:max-w-6xl!',
    '7xl': 'sm:max-w-7xl!',
    full: 'sm:max-w-[calc(100%-2rem)]!',
};

/** The classes of a modal `width` wide at most, or `fallback` wide without one. */
export function modalWidth(width: Width | null | undefined, fallback: Width) {
    return WIDTHS[width ?? fallback];
}
