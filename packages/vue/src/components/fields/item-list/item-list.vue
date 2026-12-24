<script setup lang="ts">
import { Fragment, h, type FunctionalComponent } from 'vue';
import { SortableList } from '@/components/fields/sortable';

defineOptions({ inheritAttrs: false });

// In the order that a move shows. The `render` slot draws the list as another element, such as a table's body.
const { keys } = defineProps<{
    keys: string[];
    reorderable: boolean;
    orientation?: 'vertical' | 'grid';
}>();
const emit = defineEmits<{ reorder: [order: string[]] }>();
const slots = defineSlots<{
    default: (scope: { index: number; itemKey: string; sortable: boolean }) => unknown;
    render?: (scope: { props: Record<string, unknown>; children: unknown }) => unknown;
}>();

const FixedItems: FunctionalComponent = () =>
    keys.map((itemKey, index) =>
        h(Fragment, { key: itemKey }, [slots.default({ index, itemKey, sortable: false }) as never]),
    );
</script>

<template>
    <SortableList
        v-if="reorderable"
        v-bind="$attrs"
        :keys="keys"
        :orientation="orientation"
        @reorder="(order) => emit('reorder', order)"
    >
        <template v-if="$slots.render" #render="scope"><slot name="render" v-bind="scope" /></template>
        <template #default="{ order }">
            <template v-for="itemKey in order" :key="itemKey">
                <slot
                    v-if="keys.includes(itemKey)"
                    :index="keys.indexOf(itemKey)"
                    :item-key="itemKey"
                    :sortable="true"
                />
            </template>
        </template>
    </SortableList>
    <slot v-else-if="$slots.render" name="render" :props="$attrs" :children="FixedItems" />
    <div v-else v-bind="$attrs">
        <template v-for="(itemKey, index) in keys" :key="itemKey">
            <slot :index="index" :item-key="itemKey" :sortable="false" />
        </template>
    </div>
</template>
