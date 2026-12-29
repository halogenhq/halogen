<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import type { FileItemValue } from '@halogenhq/core/files';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import EyeIcon from '@lucide/svelte/icons/eye';
    import DownloadLink from '@/components/files/download-link.svelte';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let {
        item,
        component,
        open,
    }: {
        item: FileItemValue;
        component: FileUpload;
        // For a file that the viewer shows.
        open?: ReturnType<FileOpeners['opener']>;
    } = $props();
    const t = useTranslator();
    const stored = $derived(component.downloadable ? item.downloadUrl : undefined);
    // An openable file that no viewer shows downloads.
    const opened = $derived(!stored && component.openable && !open && item.file?.downloadUrl ? item.file : undefined);
</script>

{#if stored || opened}
    <Button variant="ghost" size="icon-sm" aria-label={t('forms.fields.file_upload.download', { label: item.label })}>
        {#snippet render({ props })}
            {#if opened}
                <DownloadLink {...props} file={opened}><DownloadIcon aria-hidden="true" /></DownloadLink>
            {:else}
                <a {...props} href={stored} download={item.label}><DownloadIcon aria-hidden="true" /></a>
            {/if}
        {/snippet}
    </Button>
{/if}
{#if open}
    <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        aria-label={t('forms.fields.file_upload.open', { label: item.label })}
        {...open}
    >
        <EyeIcon aria-hidden="true" />
    </Button>
{/if}
