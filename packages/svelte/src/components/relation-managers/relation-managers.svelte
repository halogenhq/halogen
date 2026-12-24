<script module lang="ts">
    // The query string key that names the open manager's tab, whose table the server sends with the page.
    const RELATION = 'relation';

    // The tab of the record's own form or infolist, when the managers' tabs follow it.
    const CONTENT = '';
</script>

<script lang="ts">
    import type { NavigationBadge, RelationManagerTab, Resource, ResourceRecord } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { useTranslator } from '@/lib/i18n';
    import { useQueryKey } from '@/lib/use-query-key.svelte';
    import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view.svelte';
    import ManagerSection from './manager-section.svelte';
    import TabBadge from './tab-badge.svelte';

    // A manager's table loads when it first shows, and one in a tab that the user opens at once, wherever the page is
    // scrolled: a short tab that replaces a long one at the bottom of the page shortens it, which can leave the tab's panel
    // below the fold.
    let {
        tabs,
        resource,
        record,
        readOnly = false,
        content,
    }: {
        tabs: RelationManagerTab[];
        // The managers' endpoints are under the owner record's URL.
        resource: Resource;
        record: ResourceRecord;
        // As on the View page.
        readOnly?: boolean;
        // The record's own form or infolist, as the first tab.
        content?: { label: string; children: Snippet };
    } = $props();

    const t = useTranslator();
    const page = usePage<{ relationManagerBadges?: Record<string, NavigationBadge> | null }>();
    const badges = $derived(page.props.relationManagerBadges);
    const keys = $derived([...(content ? [CONTENT] : []), ...tabs.map((tab) => tab.name)]);
    const query = useQueryKey(RELATION, () => keys);
    const open = $derived(query.open);
    // Whether the user has opened a tab, whose managers then load at once.
    let opened = $state(false);
    let row = $state.raw<HTMLElement | null>(null);
    function holdRow(element: HTMLElement) {
        row = element;
        return () => (row = null);
    }
    useSelectedTabInView(
        () => row,
        () => open,
    );
    const lone = $derived(!content && tabs.length === 1 && !tabs[0].managers?.length ? tabs[0] : undefined);

    const sectionOf = (tab: RelationManagerTab) => ({
        tab,
        badge: badges?.[tab.name],
        // A reload sent before the tab's URL lands carries the URL it was sent from, which Inertia then puts back.
        wait: open !== query.landed,
        resource,
        record,
        readOnly,
    });

    function choose(value: unknown) {
        if (value === null) return;
        opened = true;
        query.setOpen(value as string);
    }
</script>

{#if lone}
    <ManagerSection {...sectionOf(lone)} heading />
{:else}
    <section class="min-w-0" aria-label={t('relation_managers.label')}>
        <Tabs value={open} onValueChange={choose}>
            <!-- The selected tab's bar hangs under it, which the scrolling list keeps room for rather than clip. -->
            <TabsList
                class="max-w-full justify-start overflow-x-auto pb-1.5 group-data-horizontal/tabs:h-auto"
                {@attach holdRow}
                variant="line"
                data-halogen-tabs=""
            >
                {#if content}
                    <TabsTrigger
                        value={CONTENT}
                        data-halogen-tab={CONTENT}
                        data-halogen-state={open === CONTENT ? 'active' : 'inactive'}
                    >
                        {content.label}
                    </TabsTrigger>
                {/if}
                {#each tabs as tab (tab.name)}
                    <TabsTrigger
                        value={tab.name}
                        data-halogen-tab={tab.name}
                        data-halogen-state={open === tab.name ? 'active' : 'inactive'}
                    >
                        {#if tab.icon}
                            <Icon name={tab.icon} />
                        {/if}{tab.label}{#if badges?.[tab.name]}<TabBadge badge={badges[tab.name]} />{/if}
                    </TabsTrigger>
                {/each}
            </TabsList>
            {#if content}
                <TabsContent class="min-w-0 pt-2" value={CONTENT}>{@render content.children()}</TabsContent>
            {/if}
            {#each tabs as tab (tab.name)}
                <TabsContent class="flex min-w-0 flex-col gap-3 pt-2 sm:gap-5" value={tab.name}>
                    {#each tab.managers?.length ? tab.managers : [tab] as member (member.name)}
                        <ManagerSection
                            {...sectionOf(member)}
                            heading={!!tab.managers?.length}
                            eager={opened && open === tab.name}
                        />
                    {/each}
                </TabsContent>
            {/each}
        </Tabs>
    </section>
{/if}
