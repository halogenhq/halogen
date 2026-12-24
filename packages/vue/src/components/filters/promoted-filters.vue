<script setup lang="ts">
import type { Filter, FilterValue } from '@halogenhq/core';
import { indicatorOf, isOnOff } from '@halogenhq/core/filters';
import { CheckIcon, ChevronDownIcon, XIcon } from '@lucide/vue';
import { computed } from 'vue';
import QuickFilter from '@/components/filters/quick-filter.vue';
import type { FiltersProps } from '@/components/filters/table-filters';
import { Button } from '@/components/patterns/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { useTranslator } from '@/lib/i18n';

defineOptions({ inheritAttrs: false });

// Each applies as it changes, and says what it keeps in place of its chip.
const { filters, values, labels, forms, optionsUrl, onApply } = defineProps<
    Pick<FiltersProps, 'values' | 'labels' | 'forms' | 'optionsUrl' | 'onApply'> & { filters: Filter[] }
>();

const t = useTranslator();
const shown = computed(() =>
    filters.map((filter) => {
        const value = values[filter.name];
        const label = value === undefined ? filter.label : indicatorOf(filter, value, labels[filter.name] ?? {}, t);
        return { filter, value, label, isOn: value !== undefined };
    }),
);

function change(name: string, value: FilterValue | undefined) {
    const { [name]: _, ...rest } = values;
    onApply(value === undefined ? rest : { ...rest, [name]: value });
}

function clear(name: string, event: MouseEvent) {
    (event.currentTarget as HTMLElement).parentElement?.querySelector('button')?.focus();
    change(name, undefined);
}
</script>

<template>
    <template v-for="{ filter, value, label, isOn } in shown" :key="filter.name">
        <Button
            v-if="isOnOff(filter)"
            :variant="isOn ? 'secondary' : 'outline'"
            class="min-w-0 shrink"
            :aria-pressed="isOn"
            @click="change(filter.name, isOn ? undefined : '1')"
        >
            <CheckIcon v-if="isOn" aria-hidden="true" />
            <span class="truncate">{{ filter.label }}</span>
        </Button>
        <!-- The hidden input that the filter's select puts after its button would keep the group's rounded end. -->
        <ButtonGroup v-else :aria-label="filter.label" class="min-w-0 [&>button:last-of-type]:rounded-e-lg!">
            <QuickFilter
                :filter="filter"
                :value="value"
                :labels="labels[filter.name] ?? {}"
                :form="forms?.[filter.name]"
                :options-url="optionsUrl"
                :label="label"
                @change="(next) => change(filter.name, next)"
            >
                <template #trigger="{ props }">
                    <Button variant="outline" class="max-w-48 min-w-0 shrink" v-bind="props">
                        <span class="truncate">{{ label }}</span>
                        <ChevronDownIcon aria-hidden="true" class="text-muted-foreground" />
                    </Button>
                </template>
            </QuickFilter>
            <Button
                v-if="isOn"
                variant="outline"
                size="icon"
                :aria-label="t('table.filters.remove', { indicator: label })"
                @click="(event: MouseEvent) => clear(filter.name, event)"
            >
                <XIcon aria-hidden="true" />
            </Button>
        </ButtonGroup>
    </template>
</template>
