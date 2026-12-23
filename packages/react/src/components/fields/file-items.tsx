import { type FileDetails, type FileUpload } from '@halogenhq/core';
import { DownloadIcon, EyeIcon, FileIcon } from 'lucide-react';
import { type ReactNode } from 'react';
import { DownloadLink } from '@/components/files/download-link';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { SortableItem } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type Item = { value: string; label: string; preview?: string; downloadUrl?: string; file?: FileDetails };

type ItemProps = {
    item: Item;
    layout: string;
    component: FileUpload;
    // For a file that the viewer shows.
    open?: ReturnType<FileOpeners['opener']>;
    handle?: ReactNode;
    children: ReactNode;
};

// With a `handle`, an item of the field's sortable list.
export function FileItem({ item, layout, component, open, handle, children }: ItemProps) {
    const t = useTranslator();
    // An openable file that no viewer shows downloads.
    const download =
        component.downloadable && item.downloadUrl ? (
            <a href={item.downloadUrl} download={item.label} />
        ) : component.openable && !open && item.file?.downloadUrl ? (
            <DownloadLink file={item.file} />
        ) : null;
    const links = (
        <>
            {download && (
                <Button
                    variant="ghost"
                    iconOnly
                    size="sm"
                    aria-label={t('forms.fields.file_upload.download', {
                        label: item.label,
                    })}
                    render={download}
                >
                    <DownloadIcon aria-hidden="true" />
                </Button>
            )}
            {open && (
                <Button
                    type="button"
                    variant="ghost"
                    iconOnly
                    size="sm"
                    aria-label={t('forms.fields.file_upload.open', { label: item.label })}
                    {...open}
                >
                    <EyeIcon aria-hidden="true" />
                </Button>
            )}
        </>
    );
    const row = (className: string, content: ReactNode) =>
        handle ? (
            <SortableItem value={item.value} className={className} render={<li />}>
                {content}
            </SortableItem>
        ) : (
            <li className={className}>{content}</li>
        );
    // A portrait's buttons sit on its corner, as a profile picture's editor puts them, rather than under it. Their tray
    // is opaque over the picture, on the surface the field shows.
    if (layout === 'avatar') {
        return row(
            'relative size-24 shrink-0',
            <>
                <Thumbnail preview={item.preview} className="size-24 rounded-full" />
                <span className="sr-only">{item.label}</span>
                <div className="absolute -end-1 -bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs empty:hidden in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover">
                    {handle}
                    {links}
                    {children}
                </div>
            </>,
        );
    }
    if (layout === 'grid') {
        return row(
            'flex min-w-0 flex-col overflow-hidden rounded-md border bg-background',
            <>
                <Thumbnail preview={item.preview} className="aspect-square size-auto w-full rounded-none" />
                <div className={cn('flex flex-wrap items-center gap-1 p-1', handle ? 'ps-1' : 'ps-2')}>
                    {handle}
                    <span className="min-w-0 flex-[1_1_5rem] truncate text-sm">{item.label}</span>
                    <div className="ms-auto flex items-center gap-1 empty:hidden">
                        {links}
                        {children}
                    </div>
                </div>
            </>,
        );
    }
    return row(
        // The buttons go under a name that they would leave too little room.
        'flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border bg-background p-2',
        <>
            {handle}
            <Thumbnail preview={item.preview} />
            <span className="min-w-0 flex-[1_1_10rem] truncate text-sm">{item.label}</span>
            <div className="ms-auto flex items-center gap-3 empty:hidden">
                {links}
                {children}
            </div>
        </>,
    );
}

type PendingProps = {
    name: string;
    layout: string;
    action?: ReactNode;
    children: ReactNode;
};

// A file that waits for the image editor, uploads or failed to.
export function PendingItem({ name, layout, action, children }: PendingProps) {
    return (
        <li
            className={cn(
                'flex items-center gap-3 rounded-md border bg-background p-2',
                layout === 'grid' && 'min-w-0 flex-col items-stretch',
            )}
        >
            {layout === 'grid' ? (
                <Thumbnail className="aspect-square size-auto w-full" />
            ) : (
                <Thumbnail className={cn(layout === 'avatar' && 'size-24 rounded-full')} />
            )}
            <div className="flex min-w-0 flex-1 items-center gap-1">
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                    <span className="truncate text-sm">{name}</span>
                    {children}
                </div>
                {action}
            </div>
        </li>
    );
}

function Thumbnail({ preview, className }: { preview?: string; className?: string }) {
    if (preview) {
        return <img src={preview} alt="" className={cn('size-10 shrink-0 rounded object-cover', className)} />;
    }
    return (
        <span className={cn('flex size-10 shrink-0 items-center justify-center rounded bg-muted', className)}>
            <FileIcon aria-hidden="true" className="size-4 text-muted-foreground" />
        </span>
    );
}
