<script lang="ts">
    import type { TableTab } from '@halogenhq/core';
    import { cappedCount } from '@halogenhq/core/table';
    import Icon from '@/components/icon.svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { useTranslator } from '@/lib/i18n';
    import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view.svelte';

    let {
        active,
        counts,
        countLimit,
        tabs,
        label,
    }: {
        tabs: TableTab[];
        active: string | undefined;
        // By name, for the tabs that show a badge, once the server counted them, unless the page says them elsewhere.
        counts?: Record<string, number>;
        countLimit?: number | null;
        // What the tabs are of, such as "Posts".
        label: string;
    } = $props();
    const t = useTranslator();
    let row = $state<HTMLElement | null>(null);
    useSelectedTabInView(
        () => row,
        () => active,
    );
    function setRow(element: HTMLElement) {
        row = element;
    }

    function badge(count: number) {
        const capped = cappedCount(count, countLimit);
        return capped === null ? count : t('table.tabs.capped_count', { count: capped });
    }
    // A status colour marks records that wait, so an empty tab's count stays gray.
    const colorOf = (tab: TableTab) => (counts?.[tab.name] ? (tab.badgeColor ?? undefined) : undefined);
</script>

<TabsList
    class="h-12! max-w-full justify-start gap-4 overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x p-0"
    {@attach setRow}
    variant="line"
    data-halogen-tabs=""
    aria-label={t('table.tabs', { label })}
>
    {#each tabs as tab (tab.name)}
        <TabsTrigger
            class="h-full focus-visible:ring-inset group-data-horizontal/tabs:after:-bottom-px"
            value={tab.name}
            data-halogen-tab={tab.name}
            data-halogen-state={tab.name === active ? 'active' : 'inactive'}
        >
            {#if tab.icon}
                <Icon name={tab.icon} aria-hidden="true" />
            {/if}{tab.label}{#if tab.badgeCount && counts?.[tab.name] !== undefined}
                <StatusBadge color={colorOf(tab)}>{badge(counts[tab.name]!)}</StatusBadge>
            {/if}
        </TabsTrigger>
    {/each}
</TabsList>
