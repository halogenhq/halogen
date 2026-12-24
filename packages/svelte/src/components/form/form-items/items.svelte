<script module lang="ts">
    import {
        isBuiltin,
        isContent,
        isCustomEntry,
        isCustomField,
        isCustomLayout,
        isEntry,
        isLayout,
        type Component,
    } from '@halogenhq/core';

    type Kind = 'field' | 'list' | 'entry' | 'layout' | 'custom-layout' | 'content' | 'unknown';
    type Item = { key: string; kind: Kind; component: Component };

    function itemOf(component: Component, index: number): Item[] {
        const item = (key: string, kind: Kind) => [{ key, kind, component }];
        if (isCustomField(component)) return item(component.name, 'field');
        if (isCustomEntry(component)) return item(`entry-${component.name}`, 'entry');
        if (isCustomLayout(component)) return item(`layout-${index}`, 'custom-layout');
        if (!isBuiltin(component)) return item(`unknown-${index}`, 'unknown');
        if (isLayout(component)) return item(`layout-${index}`, 'layout');
        if (isContent(component)) return item(`content-${index}`, 'content');
        if (isEntry(component)) return item(`entry-${component.name}`, 'entry');
        // The store carries a `Hidden` field's value, which nothing shows.
        if (component.component === 'Hidden') return [];
        const isList = component.component === 'Repeater' || component.component === 'Builder';
        return item(component.name, isList ? 'list' : 'field');
    }
</script>

<script lang="ts">
    import {
        placement,
        shownComponents,
        type ColumnSpan,
        type ContentComponent,
        type CustomEntry,
        type CustomField,
        type CustomLayout,
        type EntryComponent,
        type Flex,
        type LayoutComponent,
    } from '@halogenhq/core';
    import { isToggleRow } from '@halogenhq/core/form-layout';
    import { gridItem, type PerSize } from '@halogenhq/core/grid';
    import { sharedZone } from '@halogenhq/core/page-cards';
    import { setContext } from 'svelte';
    import { ZONE_CONTEXT, type SharedZone } from '@/components/fields/zone-context';
    import { ZoneItem, type BuiltinControl, type FormContext, type ListComponent } from '@/components/form/form-field';
    import { flexItem } from '@/components/layouts/flex';
    import UnknownComponent from '@/components/unknown-component.svelte';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import ContentItem from './content-item.svelte';
    import CustomLayoutItem from './custom-layout-item.svelte';
    import EntryItem from './entry-item.svelte';
    import FieldItem from './field-item.svelte';
    import LayoutItem from './layout-item.svelte';
    import ListItem from './list-item.svelte';

    // Each spans its `columnSpan`, or else `fallback`, from its `columnStart`. In a `flex`'s row, or one that wraps, each
    // takes its place in the row instead.
    let {
        components,
        columns,
        fallback,
        context,
        flex,
        wraps = false,
        itemClass,
        toggleRows = false,
    }: {
        components: Component[];
        columns: PerSize<number>;
        fallback: ColumnSpan;
        context: FormContext;
        flex?: Flex;
        wraps?: boolean;
        itemClass?: string;
        // Draws a toggle that spans the grid as a row of the card, its control at the end.
        toggleRows?: boolean;
    } = $props();

    const items = $derived(shownComponents(components, context.operation).flatMap(itemOf));

    function placeOf(component: Component): { class?: string; style?: string } {
        if (wraps) return { class: 'max-w-full' };
        if (flex) return { class: flexItem(flex, component as { grow?: boolean | null }) };
        const { className, style } = gridItem(
            columns,
            isBuiltin(component) ? placement(component) : component,
            fallback,
        );
        return {
            class: cn(className, itemClass, toggleRows && isToggleRow(component, fallback) && 'toggle-row'),
            style: styleOf(style),
        };
    }

    const zone = $derived.by(() => {
        if (flex || wraps || context.operation === 'view') return undefined;
        const shared = sharedZone(components, context.operation);
        return shared && { ...shared, id: `${context.idPrefix ?? ''}${shared.inputs[0].name}-time-zone` };
    });
    const zonePlace = $derived.by(() => {
        const { className, style } = gridItem(columns, {}, fallback);
        return { class: cn('min-w-0', className), style: styleOf(style) };
    });
    const said = $derived(zone ? { id: zone.id, timezone: zone.inputs[0].timezone ?? null } : null);
    setContext<SharedZone>(ZONE_CONTEXT, {
        get current() {
            return said;
        },
    });
</script>

{#each items as { key, kind, component } (key)}
    {@const place = placeOf(component)}
    {#if kind === 'field'}
        <FieldItem component={component as CustomField | BuiltinControl} {context} {...place} />
    {:else if kind === 'list'}
        <ListItem component={component as ListComponent} {context} {...place} />
    {:else if kind === 'entry'}
        <EntryItem component={component as EntryComponent | CustomEntry} {context} {...place} />
    {:else if kind === 'layout'}
        <LayoutItem component={component as LayoutComponent} {context} {...place} />
    {:else if kind === 'custom-layout'}
        <CustomLayoutItem component={component as CustomLayout} {context} {...place} />
    {:else if kind === 'content'}
        <ContentItem component={component as ContentComponent} {context} {...place} />
    {:else}
        <div class="col-span-full"><UnknownComponent name={component.component} /></div>
    {/if}
    {#if zone && component === zone.after}
        <ZoneItem id={zone.id} inputs={zone.inputs} {context} {...zonePlace} />
    {/if}
{/each}
