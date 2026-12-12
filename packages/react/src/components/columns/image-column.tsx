import type { ImageColumn } from '@halogenhq/core';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** How far a stacked image overlaps the one before it, and the width of its ring, in pixels, by default. */
const OVERLAP = 8;
const RING = 2;

/**
 * The image at the value's URL, or the images of a list of URLs, `size` pixels high (40 by default) and `imageWidth`
 * wide, or the image at `defaultUrl` without one. Each image is described by `alt`, or has an empty `alt` when
 * `decorative`. `circular` and `square` crop them, `stacked` overlaps them by `overlap` pixels, each set apart by a
 * `ring` of the page's background, `wrap` lets a list run onto more lines, and `limit` shows the first ones, followed
 * by how many more there are.
 */
export function ImageColumnCell({ column, value }: ColumnCellProps<ImageColumn>) {
    return <ImageValue format={column} value={value} size={40} />;
}

/** How an image column or an image entry shows its value. */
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

/**
 * The images at the value's URLs, `format.size` pixels high or else `size`, or `placeholder` (a dash by default)
 * without any.
 */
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
        <span className={cn('inline-flex items-center', format.wrap && 'flex-wrap', !format.stacked && 'gap-1')}>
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
