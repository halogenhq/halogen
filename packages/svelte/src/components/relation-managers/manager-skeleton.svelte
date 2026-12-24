<script module lang="ts">
    // They stand in for a table while it loads.
    const SKELETON_ROWS = 3;
</script>

<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Card } from '@/components/ui/card';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    // A relation's table while its records, or the managers' own code, are on their way.
    let { label, heading }: { label: string; heading?: Snippet } = $props();

    const t = useTranslator();
</script>

<Card class="gap-0 divide-y py-0" aria-busy="true">
    <span class="sr-only">{t('table.loading', { label })}</span>
    {#if heading}
        <div class="px-4 py-3">{@render heading()}</div>
    {/if}
    {#each { length: SKELETON_ROWS }, row (row)}
        <div class="flex h-10 items-center px-4" aria-hidden="true"><Skeleton class="h-4 w-full" /></div>
    {/each}
</Card>
