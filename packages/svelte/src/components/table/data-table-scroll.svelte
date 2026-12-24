<script lang="ts">
    import { InfiniteScroll } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { useTranslator } from '@/lib/i18n';

    // Leaves the list's address as it is.
    let {
        recordProps,
        children,
    }: {
        // Each next page joins them to those above it, and its reload asks for them beside the records.
        recordProps: string[];
        children: Snippet;
    } = $props();
    const t = useTranslator();
</script>

<!-- One child of the page, whose gaps the component's markers beside the records would each take. -->
<div>
    <InfiniteScroll class="flex flex-col gap-6" data="records" onlyNext preserveUrl params={{ only: recordProps }}>
        {@render children()}
        {#snippet loading()}
            <p class="py-3 text-center text-sm text-muted-foreground" role="status">{t('table.pagination.loading')}</p>
        {/snippet}
    </InfiniteScroll>
</div>
