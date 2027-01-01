import { useTranslator } from '@/lib/i18n';

export function AttachmentStatus({ uploading, failure }: { uploading: number; failure?: string }) {
    const t = useTranslator();
    return (
        <>
            {uploading > 0 && (
                <p role="status" className="text-sm text-muted-foreground">
                    {t('forms.fields.editor.uploading')}
                </p>
            )}
            {failure && (
                <p role="alert" className="text-sm text-destructive">
                    {failure}
                </p>
            )}
        </>
    );
}
