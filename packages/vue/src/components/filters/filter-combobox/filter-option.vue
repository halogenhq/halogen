<script setup lang="ts">
import type { FilterOption } from '@halogenhq/core/filters';
import { CHECKBOX_ITEM, CheckboxMark } from '@/components/filters/filter-select';
import { ComboboxItem } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';

const { choice, multiple, index } = defineProps<{
    choice: FilterOption;
    multiple: boolean;
    // Its place among the rows of a virtualized list.
    index?: number;
}>();
</script>

<template>
    <ComboboxItem
        :value="choice.value"
        :label="choice.label"
        :index="index"
        :class="cn(multiple && CHECKBOX_ITEM, index !== undefined && 'absolute inset-x-0 h-8')"
    >
        <CheckboxMark v-if="multiple" />
        <span class="truncate">{{ choice.label }}</span>
    </ComboboxItem>
</template>
