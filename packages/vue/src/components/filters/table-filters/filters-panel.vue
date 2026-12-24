<script setup lang="ts">
import { defersFilters, isCollapsible } from '@halogenhq/core/filters';
import { FilterIcon } from '@lucide/vue';
import { computed, ref } from 'vue';
import FiltersForm from './filters-form.vue';
import type { FiltersProps } from './props';
import AliasedIcon from '@/components/aliased-icon.vue';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { useTranslator } from '@/lib/i18n';

const { table, layout, values, labels, forms, optionsUrl, onApply } = defineProps<FiltersProps>();

const t = useTranslator();
const open = ref(true);
const form = computed(() => ({
    table,
    values,
    labels,
    forms,
    optionsUrl,
    deferred: defersFilters(table, layout),
}));
</script>

<template>
    <div v-if="!isCollapsible(layout)" role="group" :aria-label="t('table.filters.label')">
        <FiltersForm v-bind="form" @apply="onApply" />
    </div>
    <Collapsible v-else v-model:open="open" class="flex flex-col gap-3">
        <CollapsibleTrigger>
            <template #render="{ props, children }">
                <Button variant="outline" class="self-start" v-bind="props"><component :is="children" /></Button>
            </template>
            <AliasedIcon alias="tablesFiltersTriggerButton" :fallback="FilterIcon" />
            {{ open ? t('table.filters.hide') : t('table.filters.show') }}
        </CollapsibleTrigger>
        <CollapsibleContent keep-mounted>
            <div role="group" :aria-label="t('table.filters.label')">
                <FiltersForm v-bind="form" @apply="onApply" />
            </div>
        </CollapsibleContent>
    </Collapsible>
</template>
