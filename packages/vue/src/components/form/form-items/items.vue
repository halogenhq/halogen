<script lang="ts">
import type { Component as VueComponent } from 'vue';
import UnknownComponent from '@/components/unknown-component.vue';
import ContentItem from './content-item.vue';
import CustomLayoutItem from './custom-layout-item.vue';
import EntryItem from './entry-item.vue';
import FieldItem from './field-item.vue';
import LayoutItem from './layout-item.vue';
import ListItem from './list-item.vue';

type Item = { key: string; is: VueComponent; component: Component };
</script>

<script setup lang="ts">
import {
    isBuiltin,
    isContent,
    isCustomEntry,
    isCustomField,
    isCustomLayout,
    isEntry,
    isLayout,
    placement,
    shownComponents,
    type ColumnSpan,
    type Component,
    type Flex,
} from '@halogenhq/core';
import { isToggleRow } from '@halogenhq/core/form-layout';
import { gridItem, type PerSize } from '@halogenhq/core/grid';
import { sharedZone } from '@halogenhq/core/page-cards';
import { computed, provide, type StyleValue } from 'vue';
import { ZONE_CONTEXT } from '@/components/fields/zone-context';
import { ZoneItem, type FormContext } from '@/components/form/form-field';
import { flexItem } from '@/components/layouts/flex';
import { cn } from '@/lib/cn';

// Each spans its `columnSpan`, or else `fallback`, from its `columnStart`. In a `flex`'s row, or one that wraps, each
// takes its place in the row instead.
const { components, columns, fallback, context, flex, wraps, itemClass, toggleRows } = defineProps<{
    components: Component[];
    columns: PerSize<number>;
    fallback: ColumnSpan;
    context: FormContext;
    flex?: Flex;
    wraps?: boolean;
    itemClass?: string;
    // Draws a toggle that spans the grid as a row of the card, its control at the end.
    toggleRows?: boolean;
}>();

function itemOf(component: Component, index: number): Item[] {
    const item = (key: string, is: VueComponent) => [{ key, is, component }];
    if (isCustomField(component)) return item(component.name, FieldItem);
    if (isCustomEntry(component)) return item(`entry-${component.name}`, EntryItem);
    if (isCustomLayout(component)) return item(`layout-${index}`, CustomLayoutItem);
    if (!isBuiltin(component)) return item(`unknown-${index}`, UnknownComponent);
    if (isLayout(component)) return item(`layout-${index}`, LayoutItem);
    if (isContent(component)) return item(`content-${index}`, ContentItem);
    if (isEntry(component)) return item(`entry-${component.name}`, EntryItem);
    // The store carries a `Hidden` field's value, which nothing shows.
    if (component.component === 'Hidden') return [];
    const isList = component.component === 'Repeater' || component.component === 'Builder';
    return item(component.name, isList ? ListItem : FieldItem);
}
const items = computed(() => shownComponents(components, context.operation).flatMap(itemOf));

function placeOf(component: Component): { class?: string; style?: StyleValue } {
    if (wraps) return { class: 'max-w-full' };
    if (flex) return { class: flexItem(flex, component as { grow?: boolean | null }) };
    const { className, style } = gridItem(columns, isBuiltin(component) ? placement(component) : component, fallback);
    return {
        class: cn(className, itemClass, toggleRows && isToggleRow(component, fallback) && 'toggle-row'),
        style: style as StyleValue,
    };
}

const zone = computed(() => {
    if (flex || wraps || context.operation === 'view') return undefined;
    const shared = sharedZone(components, context.operation);
    return shared && { ...shared, id: `${context.idPrefix ?? ''}${shared.inputs[0].name}-time-zone` };
});
const zonePlace = computed(() => {
    const { className, style } = gridItem(columns, {}, fallback);
    return { class: cn('min-w-0', className), style: style as StyleValue };
});
provide(
    ZONE_CONTEXT,
    computed(() => (zone.value ? { id: zone.value.id, timezone: zone.value.inputs[0].timezone ?? null } : null)),
);
</script>

<template>
    <template v-for="{ key, is, component } in items" :key="key">
        <div v-if="is === UnknownComponent" class="col-span-full">
            <UnknownComponent :name="component.component" />
        </div>
        <component :is="is" v-else :component="component" :context="context" v-bind="placeOf(component)" />
        <ZoneItem
            v-if="zone && component === zone.after"
            :id="zone.id"
            :inputs="zone.inputs"
            :context="context"
            v-bind="zonePlace"
        />
    </template>
</template>
