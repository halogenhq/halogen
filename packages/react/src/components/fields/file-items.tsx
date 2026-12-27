import { type FileDetails, type FileUpload } from '@halogenhq/core';
import { DownloadIcon, EyeIcon, FileIcon } from 'lucide-react';
import { cloneElement, type ReactElement, type ReactNode } from 'react';
import { DownloadLink } from '@/components/files/download-link';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { SortableItem } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { Item, ItemActions, ItemContent, ItemHeader, ItemMedia, ItemTitle } from '@/components/ui/item';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type FileItemValue = {
    value: string;
    label: string;
    preview?: string;
    downloadUrl?: string;
    file?: FileDetails;
};

type ItemProps = {
    item: FileItemValue;
    layout: string;
    component: FileUpload;
    // For a file that the viewer shows.
    open?: ReturnType<FileOpeners['opener']>;
    handle?: ReactNode;
    // The buttons that move it.
    moves?: ReactNode;
    children: ReactNode;
};

// With a `handle`, an item of the field's sortable list.
export function FileItem({ item, layout, component, open, handle, moves, children }: ItemProps) {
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
                    size="icon-sm"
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
                    size="icon-sm"
                    aria-label={t('forms.fields.file_upload.open', { label: item.label })}
                    {...open}
                >
                    <EyeIcon aria-hidden="true" />
                </Button>
            )}
        </>
    );
    const inList = (element: ReactElement<{ children?: ReactNode }>, content: ReactNode) =>
        handle ? (
            <SortableItem value={item.value} render={element}>
                {content}
            </SortableItem>
        ) : (
            cloneElement(element, undefined, content)
        );
    // A portrait's buttons sit on its corner, as a profile picture's editor puts them, rather than under it. Their tray
    // is opaque over the picture, on the surface the field shows.
    if (layout === 'avatar') {
        return inList(
            <li className="relative size-18 shrink-0" />,
            <>
                <Thumbnail preview={item.preview} className="size-18 rounded-full" />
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
        return inList(
            <Item variant="outline" size="xs" render={<li />} />,
            <>
                <ItemHeader className="relative">
                    <Thumbnail preview={item.preview} className="aspect-square size-auto w-full" />
                    {/* The card's line has no room for them. */}
                    {moves && (
                        <div className="absolute end-1 bottom-1 flex items-center rounded-lg border bg-card p-0.5 shadow-xs in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover">
                            {moves}
                        </div>
                    )}
                </ItemHeader>
                {handle}
                <ItemContent className="min-w-20">
                    <ItemTitle className="max-w-full">
                        <span className="truncate">{item.label}</span>
                    </ItemTitle>
                </ItemContent>
                <ItemActions className="ms-auto gap-1 empty:hidden">
                    {links}
                    {children}
                </ItemActions>
            </>,
        );
    }
    return inList(
        <Item variant="outline" size="sm" render={<li />} />,
        <>
            {handle}
            <ItemMedia variant="image">
                <Thumbnail preview={item.preview} />
            </ItemMedia>
            {/* The buttons go under a name that they would leave too little room. */}
            <ItemContent className={moves ? 'min-w-24' : 'min-w-40'}>
                <ItemTitle className="max-w-full">
                    <span className="truncate">{item.label}</span>
                </ItemTitle>
            </ItemContent>
            <ItemActions className="ms-auto empty:hidden">
                {links}
                {moves}
                {children}
            </ItemActions>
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
    const grid = layout === 'grid';
    return (
        <Item variant="outline" size={grid ? 'xs' : 'sm'} render={<li />}>
            {grid ? (
                <ItemHeader>
                    <Thumbnail className="aspect-square size-auto w-full" />
                </ItemHeader>
            ) : (
                <ItemMedia variant="image" className={cn(layout === 'avatar' && 'size-18! rounded-full')}>
                    <Thumbnail className="size-full" />
                </ItemMedia>
            )}
            <ItemContent className="min-w-0">
                <ItemTitle className="max-w-full">
                    <span className="truncate">{name}</span>
                </ItemTitle>
                {children}
            </ItemContent>
            {action && <ItemActions>{action}</ItemActions>}
        </Item>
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
