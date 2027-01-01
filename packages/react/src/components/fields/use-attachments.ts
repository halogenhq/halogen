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

// The files that an editor attaches: each uploads in turn to `{panel}/uploads`, then `insert` puts its token in the
// text.
export function useAttachments(
    { target, field, maxSize, trackUpload }: Attachments,
    insert: (token: string, file: File) => void,
) {
    const panel = usePanel();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const [uploading, setUploading] = useState(0);
    const [failure, setFailure] = useState<string>();

    const attach = async (files: File[]) => {
        if (!target) return;
        for (const file of files) {
            if (maxSize != null && file.size > maxSize * 1024) {
                setFailure(t('forms.fields.file_upload.too_large', { size: formatKilobytes(maxSize, locale) }));
                continue;
            }
            const end = trackUpload?.();
            setUploading((count) => count + 1);
            try {
                insert(await uploadFile({ panelPath: panel.path, target, field, file }), file);
            } catch (error) {
                setFailure(uploadError(error) ?? t('forms.fields.file_upload.failed'));
            } finally {
                setUploading((count) => count - 1);
                end?.();
            }
        }
    };
    // Says that the editor doesn't take `file`, or without one, drops what it said.
    const refuse = (file?: File) => setFailure(file && t('forms.fields.file_upload.wrong_type', { label: file.name }));

    return { attach, refuse, uploading, failure };
}
