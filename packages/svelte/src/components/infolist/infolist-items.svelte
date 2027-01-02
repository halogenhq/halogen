<script module lang="ts">
    import type { ColumnSpan, Component, EntryStates } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';

    const ONE = gridColumns({});

    // A formatted text without a label reads as the card's own, between rules that part it from the entries around it.
    const ARTICLE = 'not-first:border-t not-first:pt-5 not-last:border-b not-last:pb-5';
</script>

<script lang="ts">
    import {
        entrySpan,
        isBuiltin,
        isCustomEntry,
        isCustomLayout,
        isEntry,
        isLayout,
        isStaticContent,
        placement,
        shownComponents,
    } from '@halogenhq/core';
    import { fallbackLocale } from '@halogenhq/core/content-locales';
    import { gridItem, type PerSize } from '@halogenhq/core/grid';
    import { isArticle } from '@halogenhq/core/value-look';
    import { EntryView } from '@/components/entries/entry';
    import { GridLayout } from '@/components/fields/grid';
    import CustomLayoutView from '@/components/layouts/custom-layout.svelte';
    import StaticContentView from '@/components/layouts/static-content.svelte';
    import UnknownComponent from '@/components/unknown-component.svelte';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import type { InfolistContext } from './context';
    import InfolistItems from './infolist-items.svelte';
    import InfolistLayout from './infolist-layout.svelte';

    // `fallback` is the span of a component without a `columnSpan`, where a short fact still takes one column. An
    // infolist holds no fields, so a field shows nothing.
    let {
        components,
        columns,
        fallback,
        context,
    }: { components: Component[]; columns: PerSize<number>; fallback: ColumnSpan; context: InfolistContext } = $props();
    const shown = $derived(shownComponents(components, 'view'));
    const keyOf = (component: Component, index: number) =>
        isCustomEntry(component) || (isBuiltin(component) && isEntry(component))
            ? `entry-${component.name}`
            : `layout-${index}`;
</script>

{#each shown as component, index (keyOf(component, index))}
    {#if isCustomEntry(component)}
        {const { className, style } = $derived(gridItem(columns, component, fallback))}
        <div class={cn('min-w-0', className)} style={styleOf(style)}>
            <EntryView
                {component}
                value={context.values[component.name]}
                url={context.urls[component.name]}
                values={context.values}
                idPrefix={context.idPrefix}
            />
        </div>
    {:else if isCustomLayout(component)}
        {const { className, style } = $derived(gridItem(columns, component, fallback))}
        <div class={cn('min-w-0', className)} style={styleOf(style)}>
            <!-- Each component it holds is a slot of its own, in a grid of one column. -->
            <CustomLayoutView {component} components={shownComponents(component.children, 'view')}>
                {#snippet child(held: Component)}
                    <GridLayout columns={ONE}>
                        <InfolistItems components={[held]} columns={ONE} fallback="full" {context} />
                    </GridLayout>
                {/snippet}
            </CustomLayoutView>
        </div>
    {:else if !isBuiltin(component)}
        <div class="col-span-full"><UnknownComponent name={component.component} /></div>
    {:else if isLayout(component)}
        {const { className, style } = $derived(gridItem(columns, placement(component), fallback))}
        <div class={cn('min-w-0', className)} style={styleOf(style)}><InfolistLayout {component} {context} /></div>
    {:else if isEntry(component)}
        {const span = $derived(fallback === 'full' ? entrySpan(component) : fallback)}
        {const { className, style } = $derived(gridItem(columns, placement(component), span))}
        <div class={cn('min-w-0', className, context.nested && isArticle(component) && ARTICLE)} style={styleOf(style)}>
            <EntryView
                {component}
                value={context.values[component.name]}
                url={context.urls[component.name]}
                values={context.values}
                fallback={fallbackLocale(context.values, component.name)}
                suffixAction={context.suffixAction}
                nested={context.nested}
                idPrefix={context.idPrefix}
            >
                {#snippet schema(
                    held: Component[],
                    inner: PerSize<number>,
                    states: EntryStates,
                    item: number,
                    fits?: boolean,
                )}
                    <GridLayout columns={inner} {fits}>
                        <InfolistItems
                            components={held}
                            columns={inner}
                            fallback={1}
                            context={{
                                ...context,
                                values: states.values,
                                urls: states.urls,
                                idPrefix: `${context.idPrefix ?? ''}${component.name}.${item}.`,
                                suffixAction: undefined,
                            }}
                        />
                    </GridLayout>
                {/snippet}
            </EntryView>
        </div>
    {:else if isStaticContent(component)}
        {const { className, style } = $derived(gridItem(columns, placement(component), fallback))}
        <div class={cn('min-w-0', className)} style={styleOf(style)}><StaticContentView {component} /></div>
    {/if}
{/each}
