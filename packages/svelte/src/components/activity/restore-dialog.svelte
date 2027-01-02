<script lang="ts">
    import { ifMatch, restoreWrite, type ActivityEntry, type ActivityRestorePreview } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { ChangeValue } from '@/components/activity-timeline';
    import MergeDialog from '@/components/form/merge-dialog.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The restore's preview in the stale-save merge's dialog, with the earlier values chosen. A save since the preview
    // restores nothing, and its toast says so.
    let {
        entry,
        preview,
        onClose,
    }: {
        entry: ActivityEntry;
        // What the restore would write on the record as it stands, which holds a change at least.
        preview: ActivityRestorePreview;
        onClose: () => void;
    } = $props();

    const t = useTranslator();
    let errors = $state<Record<string, string>>({});
    let processing = $state(false);
    const fields = $derived(
        preview.changes.map((change) => ({
            name: change.field,
            label: change.label,
            // `value` draws both sides.
            current: '',
            other: '',
            error: errors[change.field],
        })),
    );
    const changeOf = (name: string) => preview.changes.find((change) => change.field === name)!;

    function restore(chosen: string[]) {
        const body = restoreWrite(chosen);
        if (!body || !entry.restoreUrl) return onClose();
        router.post(
            entry.restoreUrl,
            { ...body },
            {
                headers: ifMatch(preview.version),
                preserveScroll: true,
                preserveState: true,
                onStart: () => void (processing = true),
                onError: (refused) => void (errors = refused),
                onSuccess: onClose,
                onFinish: () => void (processing = false),
            },
        );
    }
</script>

{#if entry.restoreUrl}
    <MergeDialog
        id={`restore-${entry.id}`}
        heading={t('activity.restore.heading')}
        description={t('activity.restore.description')}
        {fields}
        sides={{ current: t('activity.restore.current'), other: t('activity.restore.earlier') }}
        initial="other"
        confirm={t('activity.restore.label')}
        cancel={t('actions.cancel')}
        busy={processing}
        onConfirm={restore}
        onDismiss={onClose}
    >
        {#snippet value(field, side)}
            {const change = $derived(changeOf(field.name))}
            <ChangeValue {change} value={side === 'current' ? change.old : change.new} />
        {/snippet}
    </MergeDialog>
{/if}
