<script setup lang="ts">
import { DROPDOWN_WIDTHS, defersFilters } from '@halogenhq/core/filters';
import { ref, useId } from 'vue';
import FiltersHeading from '@/components/filters/filters-heading.vue';
import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
import { FilterButton } from '@/components/patterns/filter-button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

defineProps<FiltersProps>();

const t = useTranslator();
const heading = useId();
const open = ref(false);
</script>

<template>
    <Popover v-model:open="open">
        <PopoverTrigger>
            <template #render="{ props }">
                <FilterButton v-bind="props" :count="Object.keys(values).length" />
            </template>
        </PopoverTrigger>
        <PopoverContent
            align="end"
            :aria-labelledby="heading"
            :class="
                cn(
                    'responsive-dialog @container max-w-(--available-width) gap-3 p-4',
                    table.filtersFormWidth && DROPDOWN_WIDTHS[table.filtersFormWidth],
                )
            "
        >
            <FiltersHeading :values="values" @reset="onReset">
                <h2 :id="heading" class="text-base font-medium">{{ t('table.filters.label') }}</h2>
            </FiltersHeading>
            <FiltersForm
                :table="table"
                :values="values"
                :labels="labels"
                :forms="forms"
                :options-url="optionsUrl"
                :deferred="defersFilters(table, layout)"
                @apply="onApply"
                @applied="open = false"
            />
        </PopoverContent>
    </Popover>
</template>
