import type { ColorEntry } from '@halogenhq/core';
import { colorsOf } from '@halogenhq/core/value-look';
import { ColorSwatches } from '@/components/columns/color-column';
import { NARROW_VALUES } from '@/components/columns/image-column';
import { cn } from '@/lib/cn';

export function ColorEntryContent({ component, value }: { component: ColorEntry; value: unknown }) {
    const colors = colorsOf(value);
    if (!colors.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    return (
        <div className={cn('flex min-h-5 items-center text-foreground', NARROW_VALUES)}>
            <ColorSwatches colors={colors} wrap={component.wrap} />
        </div>
    );
}
