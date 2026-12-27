import { type FileDetails, type FileEntry, type FileViewer } from '@halogenhq/core';
import { canShow, fileKind, formatBytes, isFileDetails } from '@halogenhq/core/files';
import { DownloadIcon, FileIcon, FileTextIcon, FilmIcon, ImageIcon, MusicIcon, type LucideIcon } from 'lucide-react';
import { Placeholder } from '@/components/columns/placeholder';
import { DownloadLink } from '@/components/files/download-link';
import { useFileViewer, type FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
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
    if (!files.length)
        return (
            <span className="text-sm">
                <Placeholder text={component.placeholder} />
            </span>
        );
    return (
        <>
            <ul className="flex w-full max-w-xl min-w-0 flex-col gap-2">
                {files.map((file, index) => (
                    <FileRow key={index} file={file} open={canShow(file) ? opener(shown.indexOf(file)) : undefined} />
                ))}
            </ul>
            {viewer}
        </>
    );
}

type FileRowProps = { file: FileDetails; open?: ReturnType<FileOpeners['opener']> };

function FileRow({ file, open }: FileRowProps) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const Icon = file.viewer ? ICONS[file.viewer] : FileIcon;
    const download = t('files.download', { name: file.name });
    const facts = file.downloadUrl
        ? [fileKind(file) ?? t('files.kind'), file.size !== undefined && formatBytes(file.size, locale)]
        : [t('files.missing')];
    return (
        <Item variant="outline" size="sm" render={<li />}>
            <ItemMedia variant="icon">
                <Icon aria-hidden="true" />
            </ItemMedia>
            <ItemContent className="min-w-0">
                <ItemTitle className="max-w-full overflow-visible">
                    {open ? (
                        <Button
                            type="button"
                            variant="link"
                            aria-label={t('files.open', { name: file.name })}
                            className="-mx-px h-auto min-w-0 shrink p-0 pointer-coarse:-my-3"
                            {...open}
                        >
                            <span className="truncate">{file.name}</span>
                        </Button>
                    ) : (
                        <span className="truncate">{file.name}</span>
                    )}
                </ItemTitle>
                <ItemDescription>{facts.filter(Boolean).join(' · ')}</ItemDescription>
            </ItemContent>
            {file.downloadUrl && (
                <ItemActions>
                    <Button variant="ghost" size="icon-sm" aria-label={download} render={<DownloadLink file={file} />}>
                        <DownloadIcon aria-hidden="true" />
                    </Button>
                </ItemActions>
            )}
        </Item>
    );
}
