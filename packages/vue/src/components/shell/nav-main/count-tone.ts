import { colorClass, type NavigationBadge } from '@halogenhq/core';

// A count is plain text. A status colour tints it, and primary, a badge's colour unless set, and gray keep the place's
// own, so that the primary marks only what is current.
export function countTone(badge: NavigationBadge, own?: string): string | undefined {
    const { color } = badge;
    return color && color !== 'primary' && color !== 'gray' ? colorClass(color, 'text') : own;
}
