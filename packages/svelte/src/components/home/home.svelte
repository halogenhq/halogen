<script lang="ts">
    import { homeGroups, homeRecords, type DashboardProps, type HomeRecord } from '@halogenhq/core';
    import { ItemGroup } from '@/components/ui/item';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useBrowserState } from '@/lib/use-hydrated.svelte';
    import HiddenResources from './hidden-resources.svelte';
    import HomeGuide from './home-guide.svelte';
    import HomeSection from './home-section.svelte';
    import PageCard from './page-card.svelte';
    import RecentRecords from './recent-records.svelte';

    // The panel's home without a dashboard of the host's.
    let { guide, hiddenResources = [] }: Pick<DashboardProps, 'guide' | 'hiddenResources'> = $props();
    const t = useTranslator();
    const auth = useAuth();
    const panel = usePanel();
    const records = useBrowserState<HomeRecord[]>(
        () => [],
        () => homeRecords({ auth: auth.current, panel: panel.current }),
    );
    const groups = $derived(homeGroups(panel.current));
</script>

{#if !guide && hiddenResources.length === 0 && records.current.length === 0 && groups.length === 0}
    <p class="text-sm text-muted-foreground">{t('home.empty')}</p>
{:else}
    <div class="flex flex-col gap-6">
        {#if hiddenResources.length > 0}<HiddenResources resources={hiddenResources} />{/if}
        {#if guide}<HomeGuide {guide} />{/if}
        {#if records.current.length > 0}
            <HomeSection title={t('home.recent')}><RecentRecords records={records.current} /></HomeSection>
        {/if}
        {#each groups as { label, items }, index (index)}
            <HomeSection title={label}>
                <ItemGroup class="grid grid-cols-[repeat(auto-fill,minmax(min(20rem,100%),1fr))]">
                    {#each items as { item, create }, index (index)}<PageCard {item} {create} />{/each}
                </ItemGroup>
            </HomeSection>
        {/each}
    </div>
{/if}
