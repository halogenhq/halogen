<script lang="ts">
    import type { EntryStates, Infolist } from '@halogenhq/core';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The entries' states load from the record's `expansion` endpoint as the row expands, which leaves the page as it is.
    let {
        url,
        recordKey,
        id,
        infolist,
        title,
    }: {
        id: string;
        infolist: Infolist;
        // The list's resource, under which the record's `expansion` answers the row's entries.
        url: string;
        recordKey: string;
        title: string;
    } = $props();
    const t = useTranslator();
    const answer = useJson<EntryStates>(() => `${url}/${encodeURIComponent(recordKey)}/expansion`);
</script>

<div
    class="px-4 py-4 whitespace-normal group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1"
    {id}
    data-without-click=""
>
    {#if answer.data}
        <InfolistRenderer {infolist} record={answer.data.values} entryUrls={answer.data.urls} />
    {:else if answer.error !== undefined}
        <p class="text-sm text-muted-foreground" role="alert">{t('table.expand.failed')}</p>
    {:else}
        <div class="flex flex-col gap-2" role="status" aria-label={t('table.expand.loading', { title })}>
            <Skeleton class="h-4 w-1/4" />
            <Skeleton class="h-4 w-3/4" />
        </div>
    {/if}
</div>
