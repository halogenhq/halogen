// `@halogenhq/core/files`: how a stored file reads and opens over the page. A list, an infolist and a form import it, so
// it is an entry of its own, which the panel's shell leaves out.
import type { FileDetails, FileUpload, FileViewer } from './contract.gen';
import type { Translator } from './i18n';
import { isSafeUrl } from './url';

export { formatBytes } from './formatted-value';

export type ShownFile = FileDetails & { viewer: FileViewer; url: string };

const KINDS: Record<string, string> = {
    'application/pdf': 'PDF',
    'audio/mp4': 'M4A',
    'audio/mpeg': 'MP3',
    'video/quicktime': 'MOV',
};

// A signed URL is asked for again this long before it expires, in milliseconds, so that a player goes on reading.
const MARGIN = 5 * 60_000;

// Between two refreshes, whatever the browser's clock says of the links.
const REST = 10 * 60_000;

// The longest that `setTimeout` waits.
const LONGEST = 2 ** 31 - 1;

export function canShow(file: FileDetails): file is ShownFile {
    return !!file.viewer && !!file.url && (isSafeUrl(file.url) || isData(file.viewer, file.url));
}

// A docs preview has no server, so its files are `data:` URLs.
function isData(viewer: FileViewer, url: string): boolean {
    return url.startsWith(viewer === 'pdf' ? 'data:application/pdf;' : `data:${viewer}/`);
}

export function isFileDetails(value: unknown): value is FileDetails {
    return typeof value === 'object' && value !== null && 'name' in value && typeof value.name === 'string';
}

// The short name of its type, as "PDF", or of a type that the server doesn't tell, its name's extension.
export function fileKind({ name, type }: FileDetails): string | null {
    if (type) return KINDS[type] ?? type.slice(type.indexOf('/') + 1).toUpperCase();
    return /[^./]\.([a-z0-9]{1,5})$/i.exec(name)?.[1].toUpperCase() ?? null;
}

export function isExpired({ expiresAt }: FileDetails, margin = 0): boolean {
    return expiresAt !== undefined && expiresAt * 1000 - margin <= Date.now();
}

export function expiresSoon(file: FileDetails): boolean {
    return isExpired(file, MARGIN);
}

// How long until its URLs are asked for again, in milliseconds. A browser whose clock is ahead finds each new one
// expired, so a second refresh rests first.
export function refreshDelay(expiresAt: number | undefined, refreshed: boolean): number | null {
    if (expiresAt === undefined) return null;
    const due = expiresAt * 1000 - MARGIN - Date.now();
    return Math.min(Math.max(due, refreshed ? REST : 0), LONGEST);
}

export const ZOOMS = [1, 1.5, 2, 3, 4] as const;

export function zoomBy(zoom: number, step: 1 | -1): number {
    const levels = step === 1 ? ZOOMS : [...ZOOMS].reverse();
    return levels.find((level) => (level - zoom) * step > 0) ?? zoom;
}

// An openable image that the server checked is its details, and any other its URL.
export function imagesOf(value: unknown): { url: string; file?: ShownFile }[] {
    return (Array.isArray(value) ? value : [value]).flatMap((image: unknown) => {
        if (typeof image === 'string' && image !== '') return [{ url: image }];
        return isFileDetails(image) && canShow(image) ? [{ url: image.url, file: image }] : [];
    });
}

export function openLabel(t: Translator, label: string, index: number, total: number) {
    return total > 1 ? t('files.open_image', { label, current: index + 1, total }) : t('files.open', { name: label });
}

// Why a file is refused before it uploads. The limits are in kilobytes.
export function sizeProblem(file: File, { minSize, maxSize }: FileUpload) {
    if (maxSize != null && file.size > maxSize * 1024) {
        return { message: 'forms.fields.file_upload.too_large', size: maxSize } as const;
    }
    if (minSize != null && file.size < minSize * 1024) {
        return { message: 'forms.fields.file_upload.too_small', size: minSize } as const;
    }
    return undefined;
}
