import { type ActivityEntry, type ActivityRestorePreview, ifMatch, restoreWrite } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState } from 'react';
import { ChangeValue } from '@/components/activity/activity-changes';
import { MergeDialog } from '@/components/form/merge-dialog';
import { useTranslator } from '@/lib/i18n';

type Props = {
    entry: ActivityEntry;
    // What the restore would write on the record as it stands, which holds a change at least.
    preview: ActivityRestorePreview;
    onClose: () => void;
};

// The restore's preview in the stale-save merge's dialog, with the earlier values chosen. A save since the preview
// restores nothing, and its toast says so.
export function RestoreDialog({ entry, preview, onClose }: Props) {
    const t = useTranslator();
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const url = entry.restoreUrl;
    if (!url) return null;

    const restore = (chosen: string[]) => {
        const body = restoreWrite(chosen);
        if (!body) return onClose();
        router.post(
            url,
            { ...body },
            {
                headers: ifMatch(preview.version),
                preserveScroll: true,
                preserveState: true,
                onStart: () => setProcessing(true),
                onError: setErrors,
                onSuccess: onClose,
                onFinish: () => setProcessing(false),
            },
        );
    };

    return (
        <MergeDialog
            id={`restore-${entry.id}`}
            heading={t('activity.restore.heading')}
            description={t('activity.restore.description')}
            fields={preview.changes.map((change) => ({
                name: change.field,
                label: change.label,
                current: <ChangeValue change={change} value={change.old} />,
                other: <ChangeValue change={change} value={change.new} />,
                error: errors[change.field],
            }))}
            sides={{
                current: t('activity.restore.current'),
                other: t('activity.restore.earlier'),
            }}
            initial="other"
            confirm={t('activity.restore.label')}
            cancel={t('actions.cancel')}
            busy={processing}
            onConfirm={restore}
            onDismiss={onClose}
        />
    );
}
