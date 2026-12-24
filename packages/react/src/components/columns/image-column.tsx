import type { ImageColumn } from '@halogenhq/core';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// In pixels.
const OVERLAP = 8;
const RING = 2;

export function ImageColumnCell({ column, value }: ColumnCellProps<ImageColumn>) {
    return <ImageValue format={column} value={value} size={40} />;
}

export type ImageFormat = Pick<
    ImageColumn,
    | 'alt'
    | 'decorative'
    | 'circular'
    | 'size'
    | 'defaultUrl'
    | 'stacked'
    | 'limit'
    | 'imageWidth'
    | 'square'
    | 'ring'
    | 'overlap'
    | 'wrap'
>;

// An entry's images or colors stay on one line unless the entry wraps them, or its place is a phone's. The entry is the
// container: one here would have no width beside a button, where the value's own width counts.
export const NARROW_VALUES = 'min-w-0 @max-md:[&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full';

export function ImageValue({
    format,
    value,
    size: fallbackSize,
    placeholder,
}: {
    format: ImageFormat;
    value: unknown;
    size: number;
    placeholder?: string | null;
}) {
    const t = useTranslator();
    const urls = (Array.isArray(value) ? value : [value]).filter(
        (url): url is string => typeof url === 'string' && url !== '',
    );
    const sources = urls.length || !format.defaultUrl ? urls : [format.defaultUrl];
    if (!sources.length) return <Placeholder text={placeholder} />;
    const shown = format.limit ? sources.slice(0, format.limit) : sources;
    const more = sources.length - shown.length;
    const height = format.size ?? fallbackSize;
    const cropped = format.circular || format.square || format.stacked;
    const width = format.imageWidth ?? (cropped ? height : 'auto');
    const overlap = format.overlap ?? OVERLAP;
    const ring = format.ring ?? RING;

    return (
        <span
            data-cell-values=""
            className={cn('inline-flex items-center', format.wrap && 'flex-wrap', !format.stacked && 'gap-1')}
        >
            {shown.map((url, index) => (
                <img
                    key={index}
                    src={url}
                    alt={format.decorative ? '' : (format.alt ?? '')}
                    loading="lazy"
                    style={{
                        height,
                        width,
                        ...(format.stacked && {
                            marginInlineStart: index ? -overlap : 0,
                            boxShadow: `0 0 0 ${ring}px var(--color-background)`,
                        }),
                    }}
                    className={cn('max-w-none object-cover', format.circular ? 'rounded-full' : 'rounded-sm')}
                />
            ))}
            {more > 0 && (
                <span className={cn('text-xs text-muted-foreground', format.stacked && 'ps-3')}>
                    {t('table.list.more', { count: more })}
                </span>
            )}
        </span>
    );
}
