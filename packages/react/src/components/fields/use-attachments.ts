import { formatKilobytes, type UploadTarget } from '@halogenhq/core';
import { uploadError, uploadFile } from '@halogenhq/core/upload';
import { useState } from 'react';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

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
export function useAttachments(
    { target, field, maxSize, trackUpload }: Attachments,
    hold: (dropped?: DragEvent) => Place | null | undefined,
) {
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();

    const attach = async (files: File[], dropped?: DragEvent) => {
        const place = target && hold(dropped);
        if (!place) return;
        for (const file of files) {
            if (maxSize != null && file.size > maxSize * 1024) {
                setFailure(t('forms.fields.file_upload.too_large', { size: formatKilobytes(maxSize, locale) }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                place.insert(await uploadFile({ panelPath: panel.path, target, field, file }), file);
            } catch (error) {
                setFailure(uploadError(error) ?? t('forms.fields.file_upload.failed'));
            } finally {
                setUploading((count) => count - 1);
                end?.();
            }
        }
        place.release();
    };
    // Says that the editor doesn't take `file`, or without one, drops what it said.
    const refuse = (file?: File) => setFailure(file && t('forms.fields.file_upload.wrong_type', { label: file.name }));

    return { attach, refuse, uploading, failure };
}
