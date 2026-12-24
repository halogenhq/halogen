import { colorClass, type Color } from '@halogenhq/core';

// The registry's indicator is the primary's, so another colour takes its place in the bar alone.
export const barStyle = (color?: Color) => (color ? { '--primary': colorClass(color, 'chart') } : undefined);
