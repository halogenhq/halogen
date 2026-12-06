import type { ColorEntry } from '@halogenhq/core';
import { colorsOf, ColorSwatches } from '@/components/columns/color-column';

/**
 * The value, a CSS color, as a swatch beside its text, or a swatch for each color of a list, as a color column shows
 * them (see `ColorColumnCell`). Without one it shows its `placeholder`, or a dash.
 */
export function ColorEntryContent({ component, value }: { component: ColorEntry; value: unknown }) {
    const colors = colorsOf(value);
    if (!colors.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    return (
        <div className="flex text-foreground">
            <ColorSwatches colors={colors} wrap={component.wrap} />
        </div>
    );
}
