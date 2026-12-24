<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import { computed } from 'vue';
import { CHECKBOX_ITEM, CheckboxMark } from '@/components/filters/filter-select';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

const { options, value } = defineProps<{ options: SelectOption[]; value: string[] }>();
defineEmits<{ change: [value: string[]] }>();

const t = useTranslator();
const summary = computed(() =>
    value.length === 1
        ? (options.find((option) => option.value === value[0])?.label ?? value[0])
        : t('table.filters.selected', { count: value.length }),
);
</script>

<template>
    <Select multiple :items="options" :value="value" @value-change="(next: string[]) => $emit('change', next)">
        <SelectTrigger :aria-label="t('table.filters.query_builder.value')" class="min-w-32 flex-1">
            <SelectValue><span class="truncate">{{ summary }}</span></SelectValue>
        </SelectTrigger>
        <SelectContent>
            <SelectGroup>
                <SelectItem v-for="option in options" :key="option.value" :value="option.value" :class="CHECKBOX_ITEM">
                    <CheckboxMark />
                    {{ option.label }}
                </SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
</template>
