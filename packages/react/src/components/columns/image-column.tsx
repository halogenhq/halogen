import type { ImageColumn, Translator } from '@halogenhq/core';
import { canShow, isFileDetails, type ShownFile } from '@halogenhq/core/files';
import { ImageIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// In pixels.
const SIZE = 40;
const OVERLAP = 8;
const RING = 2;

export function ImageColumnCell({ column, value }: ColumnCellProps<ImageColumn>) {
    if (!column.defaultUrl && imagesOf(value).length === 0) return <EmptyImage column={column} />;
    return <ImageValue format={column} value={value} size={SIZE} />;
}

// Holds the room of an image, so that the rows and the column keep their size.
function EmptyImage({ column }: { column: ImageColumn }) {
    const t = useTranslator();
    const height = column.size ?? SIZE;
    return (
        <span
            style={{ height, width: column.imageWidth ?? height }}
            className={cn(
                'inline-flex items-center justify-center bg-muted align-middle text-muted-foreground',
                column.circular ? 'rounded-full' : 'rounded-sm',
            )}
        >
            <ImageIcon aria-hidden="true" className="size-4" />
            <span className="sr-only">{t('values.no_image')}</span>
        </span>
    );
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
    const images = imagesOf(value);
    const sources = images.length || !format.defaultUrl ? images : [{ url: format.defaultUrl }];
    const files = sources.flatMap(({ file }) => file ?? []);
    const { opener, viewer } = useFileViewer(files);
    if (!sources.length) return <Placeholder text={placeholder} />;
    const shown = format.limit ? sources.slice(0, format.limit) : sources;
    const more = sources.length - shown.length;
    const height = format.size ?? fallbackSize;
    const cropped = format.circular || format.square || format.stacked;
    const width = format.imageWidth ?? (cropped ? height : 'auto');
    const overlap = format.overlap ?? OVERLAP;
    const ring = format.ring ?? RING;
    // The images of a stack cover each other, so the stack is one button that opens at its first.
    const opensStack = !!format.stacked && files.length > 0;

    const drawn = shown.map(({ url, file }, index) => {
        const alt = format.decorative ? '' : (format.alt ?? '');
        const rounded = format.circular ? 'rounded-full' : 'rounded-sm';
        const button = !!file && !format.stacked;
        const image = (
            <img
                key={index}
                src={url}
                alt={button || opensStack ? '' : alt}
                loading="lazy"
                style={{
                    height,
                    width,
                    ...(format.stacked && {
                        marginInlineStart: index ? -overlap : 0,
                        boxShadow: `0 0 0 ${ring}px var(--color-background)`,
                    }),
                }}
                className={cn('max-w-none object-cover', rounded)}
            />
        );
        if (!button) return image;
        const place = files.indexOf(file);
        return (
            <button
                key={index}
                type="button"
                aria-label={openLabel(t, alt || file.name, place, files.length)}
                className={cn(OPENS_IMAGE, 'shrink-0', rounded)}
                {...opener(place)}
            >
                {image}
            </button>
        );
    });

    return (
        <span
            data-cell-values=""
            className={cn('inline-flex items-center', format.wrap && 'flex-wrap', !format.stacked && 'gap-1')}
        >
            {opensStack ? (
                <button
                    type="button"
                    aria-label={openLabel(t, (!format.decorative && format.alt) || files[0].name, 0, files.length)}
                    className={cn(
                        OPENS_IMAGE,
                        'inline-flex items-center',
                        format.wrap && 'flex-wrap',
                        format.circular ? 'rounded-full' : 'rounded-sm',
                    )}
                    {...opener(0)}
                >
                    {drawn}
                </button>
            ) : (
                drawn
            )}
            {more > 0 && (
                <span className={cn('text-xs text-muted-foreground', format.stacked && 'ps-3')}>
                    {t('table.list.more', { count: more })}
                </span>
            )}
            {viewer}
        </span>
    );
}

// An openable image that the server checked is its details, and any other its URL.
export function imagesOf(value: unknown): { url: string; file?: ShownFile }[] {
    return (Array.isArray(value) ? value : [value]).flatMap((image: unknown) => {
        if (typeof image === 'string' && image !== '') return [{ url: image }];
        return isFileDetails(image) && canShow(image) ? [{ url: image.url, file: image }] : [];
    });
}

export const OPENS_IMAGE =
    'block cursor-zoom-in outline-none focus-visible:relative focus-visible:ring-2 focus-visible:ring-ring';

export function openLabel(t: Translator, label: string, index: number, total: number) {
    return total > 1 ? t('files.open_image', { label, current: index + 1, total }) : t('files.open', { name: label });
}
