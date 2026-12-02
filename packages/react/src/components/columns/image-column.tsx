import { cn } from 'cn';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { useTranslator } from '@/lib/i18n';
import type { ImageColumn } from '@/types';

/**
 * The image at the value's URL, or the images of a list of URLs, `size` pixels high (40 by default), or the image at
 * `defaultUrl` without one. Each image is described by `alt`, or has an empty `alt` when `decorative`. `circular`
 * crops them to circles, `stacked` overlaps them, and `limit` shows the first ones, followed by how many more there are.
 */
export function ImageColumnCell({ column, value }: ColumnCellProps<ImageColumn>) {
    const t = useTranslator();
    const urls = (Array.isArray(value) ? value : [value]).filter(
        (url): url is string => typeof url === 'string' && url !== '',
    );
    const sources = urls.length || !column.defaultUrl ? urls : [column.defaultUrl];
    if (!sources.length) return <Placeholder />;
    const shown = column.limit ? sources.slice(0, column.limit) : sources;
    const more = sources.length - shown.length;
    const size = column.size ?? 40;
    const square = column.circular || column.stacked;

    return (
        <span className={cn('inline-flex items-center', column.stacked ? '-space-x-2' : 'gap-1')}>
            {shown.map((url, index) => (
                <img
                    key={index}
                    src={url}
                    alt={column.decorative ? '' : (column.alt ?? '')}
                    loading="lazy"
                    style={{ height: size, width: square ? size : 'auto' }}
                    className={cn(
                        'max-w-none object-cover',
                        column.circular ? 'rounded-full' : 'rounded-sm',
                        column.stacked && 'ring-2 ring-background',
                    )}
                />
            ))}
            {more > 0 && (
                <span className={cn('text-xs text-muted-foreground', column.stacked && 'pl-3')}>
                    {t('table.list.more', { count: more })}
                </span>
            )}
        </span>
    );
}
