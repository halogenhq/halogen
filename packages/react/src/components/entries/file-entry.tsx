import { type FileDetails, type FileEntry, type FileViewer } from '@halogenhq/core';
import { canShow, fileKind, formatBytes, isFileDetails } from '@halogenhq/core/files';
import { DownloadIcon, FileIcon, FileTextIcon, FilmIcon, ImageIcon, MusicIcon, type LucideIcon } from 'lucide-react';
import { Placeholder } from '@/components/columns/placeholder';
import { DownloadLink } from '@/components/files/download-link';
import { useFileViewer, type FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const ICONS: Record<FileViewer, LucideIcon> = {
    image: ImageIcon,
    pdf: FileTextIcon,
    audio: MusicIcon,
    video: FilmIcon,
};

export function FileEntryContent({ component, value }: { component: FileEntry; value: unknown }) {
    const files = (Array.isArray(value) ? value : []).filter(isFileDetails);
    const shown = files.filter(canShow);
    const { opener, viewer } = useFileViewer(shown);
    if (!files.length) return <Placeholder text={component.placeholder} />;
    return (
        <>
            <ul className="flex w-full max-w-xl min-w-0 flex-col divide-y rounded-md border text-sm">
                {files.map((file, index) => (
                    <FileRow key={index} file={file} open={canShow(file) ? opener(shown.indexOf(file)) : undefined} />
                ))}
            </ul>
            {viewer}
        </>
    );
}

type FileRowProps = { file: FileDetails; open?: ReturnType<FileOpeners['opener']> };

const NAME =
    'relative hit-area min-w-0 truncate rounded-sm text-start font-medium underline underline-offset-4 outline-ring focus-visible:outline-2 focus-visible:outline-offset-2';

function FileRow({ file, open }: FileRowProps) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const Icon = file.viewer ? ICONS[file.viewer] : FileIcon;
    const download = t('files.download', { name: file.name });
    const facts = file.downloadUrl
        ? [fileKind(file) ?? t('files.kind'), file.size !== undefined && formatBytes(file.size, locale)]
        : [t('files.missing')];
    return (
        <li className="flex min-w-0 items-center gap-3 p-2 ps-3">
            <Icon aria-hidden="true" className="size-4 shrink-0 text-muted-foreground" />
            <div className="flex min-w-0 flex-1 flex-col items-start">
                {open ? (
                    <button
                        type="button"
                        aria-label={t('files.open', { name: file.name })}
                        className={cn(NAME, 'max-w-full')}
                        {...open}
                    >
                        {file.name}
                    </button>
                ) : (
                    <span className="max-w-full truncate font-medium">{file.name}</span>
                )}
                <span className="text-xs text-muted-foreground">{facts.filter(Boolean).join(' · ')}</span>
            </div>
            {file.downloadUrl && (
                <Button variant="ghost" size="icon-sm" aria-label={download} render={<DownloadLink file={file} />}>
                    <DownloadIcon aria-hidden="true" />
                </Button>
            )}
        </li>
    );
}
