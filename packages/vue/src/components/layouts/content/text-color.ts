import { colorClass, type Color } from '@halogenhq/core';

// The muted text's unless the prime sets one.
export function textColor(color: Color | null | undefined): string {
    return color ? colorClass(color, 'text') : 'text-muted-foreground';
}
