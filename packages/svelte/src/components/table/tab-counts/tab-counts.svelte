<script lang="ts">
    import type { TableTab } from '@halogenhq/core';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import TabCount from './tab-count.svelte';
    import TabName from './tab-name.svelte';

    // The tabs' counts in figures, beside the list's chart. Each opens its tab, whose own trigger is on the list's card.
    let {
        tabs,
        active,
        countLimit,
        label,
        onTab,
    }: {
        tabs: TableTab[];
        active: string | undefined;
        countLimit?: number | null;
        // What the tabs are of, such as "Posts".
        label: string;
        onTab: (name: string) => void;
    } = $props();

    const t = useTranslator();
</script>

<div class="flex min-w-0 flex-1 @5xl/band:flex-col" role="group" aria-label={t('table.tabs', { label })}>
    {#each tabs as tab (tab.name)}
        <Button
            class="h-14 min-w-0 flex-1 justify-between gap-3 rounded-none border-0 border-e border-border px-4 last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset @5xl/band:h-auto @5xl/band:max-h-24 @5xl/band:w-full @5xl/band:border-e-0 @5xl/band:border-b @5xl/band:last:border-b-0"
            variant="ghost"
            aria-current={tab.name === active ? 'true' : undefined}
            onclick={() => onTab(tab.name)}
        >
            <TabName {tab} />
            <TabCount {tab} {countLimit} />
        </Button>
    {/each}
</div>
