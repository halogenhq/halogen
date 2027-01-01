<script lang="ts">
    import type { TableTab } from '@halogenhq/core';
    import { TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { useTranslator } from '@/lib/i18n';
    import TabCount from './tab-count.svelte';
    import TabName from './tab-name.svelte';

    // The same figures as a phone's tabs, in place of a row of them on the list's card.
    let { tabs, countLimit, label }: { tabs: TableTab[]; countLimit?: number | null; label: string } = $props();
    const t = useTranslator();
</script>

<TabsList
    class="grid! h-auto! w-full auto-cols-[minmax(max-content,1fr)] grid-flow-col justify-start gap-0 overflow-x-auto p-0"
    variant="line"
    data-halogen-tabs=""
    aria-label={t('table.tabs', { label })}
>
    {#each tabs as tab (tab.name)}
        <TabsTrigger
            class="h-18 w-full min-w-28 flex-col-reverse items-start gap-1 rounded-none border-0 border-e border-e-border px-3 text-xs last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset after:inset-x-0 after:bottom-0 after:h-0.75"
            value={tab.name}
            data-halogen-tab={tab.name}
        >
            <TabName {tab} />
            <TabCount {tab} {countLimit} />
        </TabsTrigger>
    {/each}
</TabsList>
