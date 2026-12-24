<script lang="ts">
    import type { FileEntry } from '@halogenhq/core';
    import { canShow, isFileDetails } from '@halogenhq/core/files';
    import { Placeholder } from '@/components/columns/placeholder';
    import FileRow from '@/components/entries/file-row.svelte';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';

    let { component, value }: { component: FileEntry; value: unknown } = $props();
    const files = $derived((Array.isArray(value) ? value : []).filter(isFileDetails));
    const shown = $derived(files.filter(canShow));
    const viewer = useFileViewer(() => shown);
</script>

{#if files.length === 0}
    <span class="text-sm"><Placeholder text={component.placeholder} /></span>
{:else}
    <ul class="flex w-full max-w-xl min-w-0 flex-col gap-2">
        {#each files as file, index (index)}
            <FileRow {file} open={canShow(file) ? viewer.opener(shown.indexOf(file)) : undefined} />
        {/each}
    </ul>
    <OpenedFile {viewer} />
{/if}
