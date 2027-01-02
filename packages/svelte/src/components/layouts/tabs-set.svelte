<script module lang="ts">
    import type { Tab, Tabs as TabsComponent } from '@halogenhq/core';
    import type { Snippet } from 'svelte';

    export type TabsProps = {
        component: TabsComponent;
        // `count` is how many items the relationship field of a `badgeCount` holds.
        tabs: { tab: Tab; errors: number; count?: number }[];
        tab: Snippet<[Tab]>;
    };
</script>

<script lang="ts">
    import { untrack } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
    import { useTranslator } from '@/lib/i18n';
    import { focusRevealed, mayReveal } from '@/lib/open-on-invalid';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useQueryKey } from '@/lib/use-query-key.svelte';
    import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view.svelte';

    // The URL's `tab` wins over the tab that the user last opened, which a tab set that `persistTab`s keeps, and that
    // one over the `activeTab`. Every tab stays mounted, so that its fields still submit, and the tab of the first
    // control that fails the browser's validation opens, so that the browser can show it.
    let { component, tabs, tab: content, contained = false }: TabsProps & { contained?: boolean } = $props();
    const t = useTranslator();
    const keys = $derived(tabs.map(({ tab }) => tab.key));
    const query = untrack(() =>
        useQueryKey('tab', () => keys, {
            fallback: component.activeTab,
            remember: component.persistTab ? `tabs:${keys.join(',')}` : null,
        }),
    );
    const narrow = useIsBelow(() => 'md');
    const vertical = $derived(!!component.vertical && !narrow.current);
    let list = $state<HTMLElement>();
    useSelectedTabInView(
        () => list,
        () => query.open,
    );

    function holdList(element: HTMLElement) {
        list = element;
        return () => (list = undefined);
    }

    function openOnInvalid(root: HTMLElement) {
        // The browser reports every invalid control in turn, then focuses the first, so only the first one's tab opens.
        // It runs microtasks between the reports, which are one task, so the next task ends the round.
        let reported = false;
        const reveal = (event: Event) => {
            const control = event.target as HTMLInputElement;
            if (reported || !mayReveal(control)) return;
            reported = true;
            setTimeout(() => (reported = false));
            const panels = [...root.querySelectorAll<HTMLElement>('[data-tab]')];
            const key = panels.find((panel) => panel.contains(control))?.dataset.tab;
            if (key === undefined || key === query.open) return;
            query.setOpen(key);
            focusRevealed(control);
        };
        root.addEventListener('invalid', reveal, true);
        return () => root.removeEventListener('invalid', reveal, true);
    }
</script>

<Tabs
    {@attach openOnInvalid}
    bind:value={() => query.open, (value) => value != null && query.setOpen(String(value))}
    orientation={vertical ? 'vertical' : 'horizontal'}
    data-contained={contained || undefined}
    class={contained ? 'gap-4 data-vertical:flex-row' : undefined}
>
    <!-- The builder takes no label for its tabs, so they are named as Filament names an unlabeled set. The selected tab's
    bar hangs under it, which the scrolling list keeps room for rather than clip. -->
    <TabsList
        {@attach holdList}
        variant="line"
        aria-label={t('forms.layouts.tabs')}
        class={
            vertical
                ? 'shrink-0'
                : '-ms-1 max-w-full justify-start overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x pb-1.5 group-data-horizontal/tabs:h-auto'
        }
    >
        {#each tabs as { tab, errors, count } (tab.key)}
            {const badge = $derived(
                errors > 0 ? undefined : (tab.badge ?? (count !== undefined ? String(count) : undefined)),
            )}
            <!-- Named "Profile, 1 error", so that the count reads apart from the label. -->
            <TabsTrigger
                value={tab.key}
                aria-label={errors > 0 ? t('forms.layouts.tab_errors', { label: tab.label, count: errors }) : undefined}
            >
                {#if tab.icon}<Icon name={tab.icon} />{/if}
                {tab.label}
                <!-- Named "Beats 3", apart from the label; the flex layout drops the space. -->
                {#if badge !== undefined}
                    {' '}<StatusBadge color={tab.badgeColor ?? undefined}>{badge}</StatusBadge>
                {/if}
                {#if errors > 0}<StatusBadge aria-hidden="true" color="danger">{errors}</StatusBadge>{/if}
            </TabsTrigger>
        {/each}
    </TabsList>
    {#each tabs as { tab } (tab.key)}
        <TabsContent value={tab.key} data-tab={tab.key} keepMounted class="min-w-0">{@render content(tab)}</TabsContent>
    {/each}
</Tabs>
