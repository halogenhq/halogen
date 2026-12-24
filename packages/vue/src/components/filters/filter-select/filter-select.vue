<script setup lang="ts">
import { chosenSummary, placeholder, toList, type FilterOf, type FilterOption } from '@halogenhq/core/filters';
import { SelectTrigger as BareTrigger } from '@ui-sdk/vue/select';
import { computed } from 'vue';
import CheckboxMark from './checkbox-mark.vue';
import { CHECKBOX_ITEM, type FilterEmits, type FilterProps, type FilterSlots } from './filter';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A select has no use for the `optionsUrl` that every filter is given.
defineOptions({ inheritAttrs: false });

// The first choice doesn't filter, and neither does a `multiple` filter without a choice.
const { filter, value, labels, labelId, options, popup } = defineProps<
    Omit<FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter' | 'SelectFilter'>>, 'optionsUrl'> & {
        options: FilterOption[];
    }
>();
const emit = defineEmits<FilterEmits>();
defineSlots<FilterSlots>();

const t = useTranslator();
const all = computed(() => placeholder(filter, t));
const multiple = computed(() => filter.component === 'SelectFilter' && filter.multiple === true);
const items = computed(() => (multiple.value ? options : [{ value: '', label: all.value }, ...options]));
const chosen = computed(() => (multiple.value ? toList(value) : typeof value === 'string' ? value : ''));

const change = (next: string | string[] | null) => emit('change', next?.length ? next : undefined);

// As wide as its options rather than a small button.
const place = computed(() => (popup ? ({ align: 'start', alignItemWithTrigger: false } as const) : undefined));
</script>

<template>
    <Select
        :multiple="multiple"
        :items="items"
        :placeholder="all"
        :value="chosen"
        :default-open="popup?.defaultOpen"
        @value-change="change"
        @open-change="(open: boolean) => popup?.onOpenChange?.(open)"
        @open-change-complete="(open: boolean) => popup?.onOpenChangeComplete?.(open)"
    >
        <BareTrigger v-if="popup" :aria-label="popup.label">
            <template #render="{ props }"><slot name="trigger" :props="props" /></template>
        </BareTrigger>
        <!-- UI SDK marks a placeholder only when nothing is selected, and the choice that doesn't filter is selected, so
            the trigger takes the placeholder's tone itself while the table isn't filtered by it. -->
        <SelectTrigger
            v-else
            :aria-labelledby="labelId"
            :class="cn('w-full', value === undefined && 'text-muted-foreground')"
        >
            <SelectValue>
                <span class="truncate">{{ chosenSummary(filter, value, labels, t) }}</span>
            </SelectValue>
        </SelectTrigger>
        <SelectContent v-bind="place" :class="popup && 'w-auto min-w-48'">
            <SelectGroup>
                <SelectItem
                    v-for="item in items"
                    :key="item.value"
                    :value="item.value"
                    :class="multiple ? CHECKBOX_ITEM : undefined"
                >
                    <CheckboxMark v-if="multiple" />
                    {{ item.label }}
                </SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
</template>
