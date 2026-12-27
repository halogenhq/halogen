<script lang="ts">
    import type { RecordView as View } from '@halogenhq/core';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';

    // Takes the place of the panel's in the card, whose records always come with an infolist, so that no form control
    // comes with it.
    let { resource, record, entryUrls }: View = $props();
</script>

{#if resource.infolist}
    <InfolistRenderer infolist={resource.infolist} {record} {entryUrls} />
{/if}
