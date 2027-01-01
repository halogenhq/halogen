import { formatKilobytes, type UploadTarget } from '@halogenhq/core';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';

export type Attachments = {
    // An attachment's token binds to it. Without it, the editor attaches no file.
    target?: UploadTarget;
    field: string;
    maxSize?: number | null;
    // The form doesn't save until the returned function ends the upload.
    trackUpload?: () => () => void;
};

// Where the files that come together go in the editor's text, until `release`.
type Place = { insert: (token: string, file: File) => void; release: () => void };

// The files that an editor attaches: each uploads in turn to `{panel}/uploads`, then its token goes in at the place that
// `hold` kept for them as they came, or none while the editor isn't there.
export function useAttachments(options: () => Attachments, hold: (dropped?: DragEvent) => Place | null | undefined) {
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    let uploading = $state(0);
    let failure = $state<string>();

    async function attach(files: File[], dropped?: DragEvent) {
        const { target, field, maxSize, trackUpload } = options();
        const place = target && hold(dropped);
        if (!place) return;
        for (const file of files) {
            if (maxSize != null && file.size > maxSize * 1024) {
                const size = formatKilobytes(maxSize, locale.current);
                failure = t('forms.fields.file_upload.too_large', { size });
                continue;
            }
            const end = trackUpload?.();
            uploading += 1;
            try {
                place.insert(await uploadFile({ panelPath: panel.current.path, target, field, file }), file);
            } catch (error) {
                failure = uploadError(error) ?? t('forms.fields.file_upload.failed');
            } finally {
                uploading -= 1;
                end?.();
            }
        }
        place.release();
    }

    // Says that the editor doesn't take `file`, or without one, drops what it said.
    function refuse(file?: File) {
        failure = file && t('forms.fields.file_upload.wrong_type', { label: file.name });
    }

    return {
        attach,
        refuse,
        get uploading() {
            return uploading;
        },
        get failure() {
            return failure;
        },
    };
}
