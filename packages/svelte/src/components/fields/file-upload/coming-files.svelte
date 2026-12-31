<script lang="ts">
    import type { PendingUpload } from '@halogenhq/core/upload';
    import XIcon from '@lucide/svelte/icons/x';
    import { Button } from '@/components/patterns/button';
    import { ProgressBar } from '@/components/patterns/progress-bar';
    import { useTranslator } from '@/lib/i18n';
    import type { Editing } from './files';
    import PendingItem from './pending-item.svelte';

    // The images that wait for the editor, then the uploads.
    let {
        editing,
        pending,
        layout,
        onDismiss,
    }: {
        editing: Editing[];
        pending: readonly PendingUpload[];
        layout: string;
        onDismiss: (file: PendingUpload) => void;
    } = $props();
    const t = useTranslator();
</script>

{#each editing as { key, file } (key)}
    <PendingItem name={file.name} {layout}>
        <span role="status" class="text-sm text-muted-foreground">
            {t('forms.fields.file_upload.editing', { label: file.name })}
        </span>
    </PendingItem>
{/each}
{#each pending as file (file.key)}
    <PendingItem name={file.name} {layout}>
        {#if file.error}
            <span role="alert" class="text-sm text-destructive">{file.error}</span>
        {:else}
            <ProgressBar value={file.progress} label={t('forms.fields.file_upload.uploading', { label: file.name })} />
        {/if}
        {#snippet action()}
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                data-file-remove=""
                aria-label={t('forms.fields.file_upload.remove', { label: file.name })}
                onclick={() => onDismiss(file)}
            >
                <XIcon aria-hidden="true" />
            </Button>
        {/snippet}
    </PendingItem>
{/each}
