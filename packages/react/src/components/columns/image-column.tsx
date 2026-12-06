import type { ImageColumn } from '@halogenhq/core';
import { cn } from 'cn';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { useTranslator } from '@/lib/i18n';

/**
 * The image at the value's URL, or the images of a list of URLs, `size` pixels high (40 by default), or the image at
 * `defaultUrl` without one. Each image is described by `alt`, or has an empty `alt` when `decorative`. `circular`
 * crops them to circles, `stacked` overlaps them, and `limit` shows the first ones, followed by how many more there are.
 */
export function ImageColumnCell({ column, value }: ColumnCellProps<ImageColumn>) {
    return <ImageValue format={column} value={value} size={40} />;
}

/** How an image column or an image entry shows its value. */
export type ImageFormat = Pick<
    ImageColumn,
    'alt' | 'decorative' | 'circular' | 'size' | 'defaultUrl' | 'stacked' | 'limit'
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
    const size = format.size ?? fallbackSize;
    const square = format.circular || format.stacked;

    return (
        <span className={cn('inline-flex items-center', format.stacked ? '-space-x-2' : 'gap-1')}>
            {shown.map((url, index) => (
                <img
                    key={index}
                    src={url}
                    alt={format.decorative ? '' : (format.alt ?? '')}
                    loading="lazy"
                    style={{ height: size, width: square ? size : 'auto' }}
                    className={cn(
                        'max-w-none object-cover',
                        format.circular ? 'rounded-full' : 'rounded-sm',
                        format.stacked && 'ring-2 ring-background',
                    )}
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
