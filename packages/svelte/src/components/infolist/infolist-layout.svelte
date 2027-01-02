<script module lang="ts">
    import { isBuiltin, type BuiltinComponent, type Component } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';

    type Group = Extract<BuiltinComponent, { component: 'Group' }>;

    const ONE = gridColumns({});

    // A group that stacks its components without columns or a condition of its own.
    function isColumn(component: Component): component is Group {
        return (
            isBuiltin(component) &&
            component.component === 'Group' &&
            !Object.values(component.columns ?? {}).some((count) => count > 1)
        );
    }
</script>

<script lang="ts">
    import { shownComponents, type LayoutComponent, type Tab } from '@halogenhq/core';
    import { flexColumn, flexItem } from '@halogenhq/core/form-layout';
    import { listCount, mainColumn } from '@halogenhq/core/page-cards';
    import SectionLayout from '@/components/fields/section.svelte';
    import FieldsetLayout from '@/components/layouts/fieldset.svelte';
    import { FlexLayout } from '@/components/layouts/flex';
    import TabsLayout from '@/components/layouts/tabs.svelte';
    import { cn } from '@/lib/cn';
    import type { InfolistContext } from './context';
    import InfolistGrid from './infolist-grid.svelte';
    import InfolistItems from './infolist-items.svelte';
    import LazySection from './lazy-section.svelte';

    let { component, context }: { component: LayoutComponent; context: InfolistContext } = $props();
    const inner = $derived<InfolistContext>({ ...context, after: undefined });

    const tabsOf = (children: Component[]) =>
        children
            .filter((child): child is Extract<BuiltinComponent, { component: 'Tab' }> => child.component === 'Tab')
            .map((tab) => ({ tab, errors: 0 }));
</script>

{#if component.component === 'Section'}
    {const nested = $derived({ ...context, nested: true })}
    <SectionLayout
        {component}
        invalid={false}
        nested={context.nested}
        count={listCount(component.children, {
            ...context.values,
            ...(component.lazy && context.lazyEntries[component.lazy]?.values),
        })}
        recordAction={context.headerAction}
    >
        {#if component.lazy}
            <LazySection section={component.lazy} heading={component.heading} context={nested}>
                {#snippet children(loaded)}
                    <InfolistGrid components={component.children} columns={component.columns} context={loaded} />
                {/snippet}
            </LazySection>
        {:else}
            <InfolistGrid components={component.children} columns={component.columns} context={nested} />
        {/if}
    </SectionLayout>
{:else if component.component === 'Flex'}
    {const main = $derived(context.after && mainColumn([component], 'view'))}
    <FlexLayout {component}>
        {#each shownComponents(component.children, 'view') as child, index (index)}
            {const item = $derived(flexItem(component, child as { grow?: boolean | null }))}
            {const after = $derived(child === main ? context.after : undefined)}
            {#if isColumn(child)}
                <div class={cn(item, flexColumn(component))}>
                    <InfolistItems components={child.children} columns={ONE} fallback="full" context={inner} />
                    {@render after?.()}
                </div>
            {:else}
                <div class={cn(item, after && 'flex flex-col gap-3 sm:gap-5')}>
                    <InfolistGrid components={[child]} isOwn context={inner} />
                    {@render after?.()}
                </div>
            {/if}
        {/each}
    </FlexLayout>
{:else if component.component === 'Fieldset'}
    <FieldsetLayout {component}>
        <InfolistGrid components={component.children} columns={component.columns} isOwn {context} />
    </FieldsetLayout>
{:else if component.component === 'Tabs'}
    {const held = $derived({ ...context, nested: context.nested || (component.contained ?? true) })}
    <TabsLayout {component} tabs={tabsOf(component.children)}>
        {#snippet tab(shown: Tab)}
            <InfolistGrid components={shown.children} columns={shown.columns} context={held} />
        {/snippet}
    </TabsLayout>
{:else if component.component === 'Grid' || component.component === 'Group' || component.component === 'FusedGroup'}
    <!-- An infolist holds no fields, so fused ones show only what else the group holds. -->
    <InfolistGrid components={component.children} columns={component.columns} isOwn {context} />
{:else if component.component === 'Tab' || component.component === 'Step'}
    <!-- Only tabs and a wizard hold a tab and a step, and an infolist has no wizard, so one anywhere else shows its
    components as they are. -->
    <InfolistGrid components={component.children} columns={component.columns} {context} />
{:else}
    <!-- A date range shows nothing, as its pickers do. -->
    <InfolistGrid components={component.children} {context} />
{/if}
