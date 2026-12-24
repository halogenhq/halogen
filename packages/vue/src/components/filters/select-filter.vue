<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The searching list, with its sheet and its virtual rows, loads with the first list that has a filter that searches.
const FilterCombobox = lazyPart(() => import('@/components/filters/filter-combobox/filter-combobox.vue'));
</script>

<script setup lang="ts">
import { searchesOptions, selectOptions, type FilterOf } from '@halogenhq/core/filters';
import { computed } from 'vue';
import { FilterSelect, type FilterEmits, type FilterProps, type FilterSlots } from '@/components/filters/filter-select';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

const { filter, value, labels, labelId, popup } = defineProps<FilterProps<FilterOf<'SelectFilter'>>>();
defineEmits<FilterEmits>();
defineSlots<FilterSlots>();

const t = useTranslator();
const options = computed(() => selectOptions(filter, t));
const control = computed(() => ({ filter, value, labels, labelId, popup, options: options.value }));
</script>

<template>
    <FilterSelect v-if="!searchesOptions(filter, options)" v-bind="control" @change="(next) => $emit('change', next)">
        <template v-if="$slots.trigger" #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
    </FilterSelect>
    <PartSuspense v-else>
        <FilterCombobox v-bind="control" :options-url="optionsUrl" @change="(next) => $emit('change', next)">
            <template v-if="$slots.trigger" #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
        </FilterCombobox>
        <template #fallback>
            <slot v-if="$slots.trigger" name="trigger" :props="{}" />
            <Skeleton v-else aria-hidden="true" class="h-8 w-full" />
        </template>
    </PartSuspense>
</template>
