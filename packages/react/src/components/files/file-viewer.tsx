import {
    expiresSoon,
    fileKind,
    formatBytes,
    isExpired,
    refreshDelay,
    zoomBy,
    ZOOMS,
    type ShownFile,
} from '@halogenhq/core/files';
import { announce } from '@ui-sdk/core';
import {
    ChevronLeftIcon,
    ChevronRightIcon,
    DownloadIcon,
    ExternalLinkIcon,
    ScanIcon,
    ZoomInIcon,
    ZoomOutIcon,
    type LucideIcon,
} from 'lucide-react';
import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { DownloadLink } from '@/components/files/download-link';
import { useFileRefresh } from '@/components/files/file-refresh';
import { DialogContent } from '@/components/patterns/dialog';
import { Button } from '@/components/ui/button';
import { Dialog, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

type Props = {
    files: ShownFile[];
    index: number;
    open: boolean;
    onIndexChange: (index: number) => void;
    onClose: () => void;
    // After the dialog's exit.
    onClosed: () => void;
};

export function FileViewer({ files, index, open, onIndexChange, onClose, onClosed }: Props) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [zoom, setZoom] = useState(1);
    const file = files[index];
    const place = { current: index + 1, total: files.length };
    const several = files.length > 1;

    const walk = (step: number) => {
        const next = (index + step + files.length) % files.length;
        setZoom(1);
        onIndexChange(next);
        announce(t('files.viewer.shown', { ...place, name: files[next].name, current: next + 1 }));
    };
    const isImage = file.viewer === 'image';
    const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
        if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
        // A player seeks with the arrows, and a zoomed image scrolls with them.
        const held = event.target instanceof HTMLMediaElement || zoom > 1;
        const isForward = event.key === (isRightToLeft(event.currentTarget) ? 'ArrowLeft' : 'ArrowRight');
        if (several && !held && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) walk(isForward ? 1 : -1);
        else if (isImage && (event.key === '+' || event.key === '=')) setZoom(zoomBy(zoom, 1));
        else if (isImage && event.key === '-') setZoom(zoomBy(zoom, -1));
        else if (isImage && event.key === '0') setZoom(1);
        else return;
        event.preventDefault();
    };

    const facts = [
        fileKind(file) ?? t('files.kind'),
        file.size !== undefined && formatBytes(file.size, locale),
        several && t('files.viewer.position', place),
    ].filter(Boolean);
    return (
        <Dialog
            open={open}
            onOpenChange={(next) => !next && onClose()}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <DialogContent
                // Out of the cell or the entry that opened it, whose styles cap an image.
                container={body}
                initialFocus="content"
                className={cn(
                    'responsive-dialog modal gap-3 sm:max-w-5xl',
                    (several || file.viewer !== 'audio') && 'h-dvh',
                )}
                onKeyDown={onKeyDown}
            >
                <DialogHeader className="gap-1 pe-8">
                    <DialogTitle className="truncate leading-snug" title={file.name}>
                        {file.name}
                    </DialogTitle>
                    <DialogDescription>{facts.join(' · ')}</DialogDescription>
                </DialogHeader>
                <Stage key={index} file={file} zoom={zoom} onZoom={setZoom} />
                <div className="@container flex flex-wrap items-center gap-2">
                    {several && (
                        <div className="flex gap-1">
                            <IconButton
                                icon={ChevronLeftIcon}
                                label={t('files.viewer.previous')}
                                flips
                                onClick={() => walk(-1)}
                            />
                            <IconButton
                                icon={ChevronRightIcon}
                                label={t('files.viewer.next')}
                                flips
                                onClick={() => walk(1)}
                            />
                        </div>
                    )}
                    {isImage && (
                        <div className="flex gap-1">
                            <IconButton
                                icon={ZoomOutIcon}
                                label={t('files.viewer.zoom_out')}
                                disabled={zoom === 1}
                                onClick={() => setZoom(zoomBy(zoom, -1))}
                            />
                            <IconButton
                                icon={ScanIcon}
                                label={t('files.viewer.zoom_reset')}
                                disabled={zoom === 1}
                                onClick={() => setZoom(1)}
                            />
                            <IconButton
                                icon={ZoomInIcon}
                                label={t('files.viewer.zoom_in')}
                                disabled={zoom === ZOOMS.at(-1)}
                                onClick={() => setZoom(zoomBy(zoom, 1))}
                            />
                        </div>
                    )}
                    <div className="ms-auto flex gap-1">
                        {file.downloadUrl && (
                            <Button
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface)}
                                render={<DownloadLink file={file} />}
                            >
                                <DownloadIcon aria-hidden="true" />
                                <span className="@max-md:sr-only">{t('files.viewer.download')}</span>
                            </Button>
                        )}
                        <Button
                            variant="outline"
                            size="sm"
                            className={cn('h-control-sm', controlSurface)}
                            render={<a href={file.url} target="_blank" rel="noopener noreferrer" />}
                        >
                            <ExternalLinkIcon aria-hidden="true" />
                            <span className="@max-md:sr-only">{t('files.viewer.open_tab')}</span>
                        </Button>
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    );
}

type IconButtonProps = { icon: LucideIcon; label: string; flips?: boolean; disabled?: boolean; onClick: () => void };

// Disabled for assistive technology alone, so that the focus stays on it.
function IconButton({ icon: Icon, label, flips, disabled, onClick }: IconButtonProps) {
    return (
        <Button
            variant="outline"
            size="icon-sm"
            className={cn('size-control-sm aria-disabled:opacity-50', controlSurface)}
            aria-label={label}
            aria-disabled={disabled || undefined}
            onClick={disabled ? undefined : onClick}
        >
            <Icon aria-hidden="true" className={cn(flips && 'rtl:-scale-x-100')} />
        </Button>
    );
}

type StageProps = { file: ShownFile; zoom: number; onZoom: (zoom: number) => void };

// One file, whose URL stays as it is while it shows: a refresh gives another, and a PDF would start over. An expired
// one is asked for first, and one that fails once more.
function Stage({ file, zoom, onZoom }: StageProps) {
    const t = useTranslator();
    const refresh = useFileRefresh();
    const [url, setUrl] = useState(() => (refresh && expiresSoon(file) ? null : file.url));
    const [state, setState] = useState<'loading' | 'shown' | 'failed'>('loading');
    // A frame says nothing of a PDF that it can't load, so one whose link can't be asked for again isn't tried.
    const [unread] = useState(
        () => file.viewer === 'pdf' && (navigator.pdfViewerEnabled === false || (!refresh && isExpired(file))),
    );
    const latest = useRef(file);
    useLayoutEffect(() => {
        latest.current = file;
    });

    const [refreshed, setRefreshed] = useState(0);
    const awaited = useRef(url === null);
    const { expiresAt } = file;
    useEffect(() => {
        if (awaited.current && refreshed) {
            awaited.current = false;
            setUrl(latest.current.url);
            // The element says nothing more of a URL that it tried.
            if (latest.current.url === url) setState('failed');
        }
        if (!refresh) return;
        const delay = refreshDelay(expiresAt, refreshed > 0);
        if (delay === null) return;
        const timer = setTimeout(() => void refresh().then(() => setRefreshed((count) => count + 1)), delay);
        return () => clearTimeout(timer);
    }, [refresh, expiresAt, refreshed, url]);

    const retried = useRef(false);
    const onError = () => {
        if (!refresh || retried.current) return setState('failed');
        retried.current = true;
        awaited.current = true;
        setState('loading');
        void refresh().then(() => setRefreshed((count) => count + 1));
    };
    const onReady = () => setState('shown');

    const problem =
        unread || state === 'failed'
            ? t(isExpired(file) ? 'files.viewer.expired' : unread ? 'files.viewer.no_pdf' : 'files.viewer.failed')
            : null;
    return (
        <div className="@container-size relative flex min-h-0 flex-1 overflow-hidden rounded-md bg-muted">
            {problem ? (
                <p role="alert" className="m-auto max-w-sm p-4 text-center text-sm text-muted-foreground">
                    {problem}
                </p>
            ) : (
                <>
                    {state === 'loading' && (
                        <p
                            role="status"
                            className="absolute inset-0 m-auto h-fit text-center text-sm text-muted-foreground"
                        >
                            {t('files.viewer.loading')}
                        </p>
                    )}
                    {url && <Media file={file} url={url} zoom={zoom} {...{ onZoom, onReady, onError }} />}
                </>
            )}
        </div>
    );
}

type MediaProps = StageProps & { url: string; onReady: () => void; onError: () => void };

function Media({ file, url, zoom, onZoom, onReady, onError }: MediaProps) {
    switch (file.viewer) {
        case 'image':
            return <ZoomedImage key={url} {...{ file, url, zoom, onZoom, onReady, onError }} />;
        case 'pdf':
            // Without `sandbox`, in which no browser draws a PDF. The panel answers the URL with PDFs alone.
            return <iframe src={url} title={file.name} className="relative size-full" onLoad={onReady} />;
        case 'audio':
            return (
                // oxlint-disable-next-line jsx-a11y/media-has-caption -- a stored file has no captions beside it
                <audio
                    controls
                    src={url}
                    aria-label={file.name}
                    className="m-auto w-full max-w-xl px-4"
                    onLoadedMetadata={onReady}
                    onError={onError}
                />
            );
        case 'video':
            return (
                // oxlint-disable-next-line jsx-a11y/media-has-caption -- a stored file has no captions beside it
                <video
                    controls
                    playsInline
                    src={url}
                    aria-label={file.name}
                    className="size-full object-contain"
                    onLoadedMetadata={onReady}
                    onError={onError}
                />
            );
    }
}

// It fits the window at a zoom of 1, and past it scrolls about its middle, which the arrows, a finger and a wheel do.
function ZoomedImage({ file, url, zoom, onZoom, onReady, onError }: MediaProps) {
    const t = useTranslator();
    const scroller = useRef<HTMLDivElement>(null);
    const [size, setSize] = useState<{ width: number; height: number } | null>(null);
    const last = useRef(zoom);
    useLayoutEffect(() => {
        const box = scroller.current!;
        const ratio = zoom / last.current;
        last.current = zoom;
        box.scrollLeft = (box.scrollLeft + box.clientWidth / 2) * ratio - box.clientWidth / 2;
        box.scrollTop = (box.scrollTop + box.clientHeight / 2) * ratio - box.clientHeight / 2;
    }, [zoom]);
    const scale = size && size.width / size.height;
    return (
        // Left to right, as an image is, so that its scroll counts from the left. The buttons zoom for whoever can't click
        // twice, and the focus is what lets the arrows scroll.
        // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-interactions
        <div
            ref={scroller}
            dir="ltr"
            role="group"
            aria-label={t('files.viewer.image', { zoom: zoom * 100 })}
            // oxlint-disable-next-line jsx-a11y/no-noninteractive-tabindex
            tabIndex={zoom > 1 ? 0 : -1}
            className="flex size-full overflow-auto rounded-md outline-none focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset"
            onDoubleClick={() => onZoom(zoom === 1 ? 2 : 1)}
        >
            <img
                src={url}
                alt={file.name}
                className={cn('m-auto max-w-none shrink-0', !size && 'opacity-0')}
                style={
                    size && scale
                        ? {
                              width: `calc(${zoom} * min(${size.width}px, 100cqw, 100cqh * ${scale}))`,
                              aspectRatio: scale,
                          }
                        : undefined
                }
                onLoad={({ currentTarget: { naturalWidth, naturalHeight } }) => {
                    if (naturalWidth && naturalHeight) setSize({ width: naturalWidth, height: naturalHeight });
                    onReady();
                }}
                onError={onError}
            />
        </div>
    );
}

function isRightToLeft(element: HTMLElement) {
    return getComputedStyle(element).direction === 'rtl';
}
