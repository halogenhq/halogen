<script setup lang="ts">
import type { FilterOption } from '@halogenhq/core/filters';
import { ComboboxList } from '@ui-sdk/vue/combobox';
import { ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import FilterOptionItem from './filter-option.vue';
import { elementOf } from '@/lib/element-of';

// The rows of a long list that are in view alone.
const { multiple } = defineProps<{ multiple: boolean }>();

// Beyond each edge of the view, so that a quick scroll shows no gap.
const OVERSCAN = 4;

const list = useTemplateRef<ComponentPublicInstance>('list');
const scroller = () => elementOf(list.value);
const scrollTop = ref(0);
const row = ref(36);

// The rows are as high as the density's controls, which each row that shows tells.
const measure = (option: unknown) => {
    const height = elementOf(option as ComponentPublicInstance | null)?.offsetHeight;
    if (height) row.value = height;
};

const shown = (items: FilterOption[]) => {
    const height = scroller()?.clientHeight ?? 288;
    const start = Math.max(0, Math.floor(scrollTop.value / row.value) - OVERSCAN);
    const end = Math.min(items.length, Math.ceil((scrollTop.value + height) / row.value) + OVERSCAN);
    return items.slice(start, end).map((choice, offset) => ({ choice, index: start + offset }));
};

defineExpose({
    // Scrolls the row at `index` into the view, which renders it.
    reveal(index: number) {
        const element = scroller();
        if (!element || index < 0) return;
        const top = index * row.value;
        if (top < element.scrollTop) element.scrollTop = top;
        else if (top + row.value > element.scrollTop + element.clientHeight)
            element.scrollTop = top + row.value - element.clientHeight;
    },
});
</script>

<template>
    <ComboboxList
        ref="list"
        v-slot="{ state }"
        class="relative max-h-72 overflow-y-auto overscroll-contain p-1 group-data-[presentation=sheet]/combobox-content:max-h-none group-data-[presentation=sheet]/combobox-content:flex-1"
        @scroll="(event: Event) => (scrollTop = (event.currentTarget as HTMLElement).scrollTop)"
    >
        <div class="relative" :style="{ height: `${state.items.length * row}px` }">
            <FilterOptionItem
                v-for="{ choice, index } in shown(state.items as FilterOption[])"
                :key="choice.value"
                :ref="measure"
                :choice="choice"
                :multiple="multiple"
                :index="index"
                :style="{ top: `${index * row}px` }"
            />
        </div>
    </ComboboxList>
</template>
