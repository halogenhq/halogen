<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { CalendarMonthSelect, CalendarYearSelect } from '@ui-sdk/vue/calendar';

const { kind } = defineProps<{ kind: 'month' | 'year' }>();
</script>

<template>
    <component
        :is="kind === 'month' ? CalendarMonthSelect : CalendarYearSelect"
        :aria-label="kind === 'month' ? 'Month' : 'Year'"
        class="absolute inset-0 bg-popover opacity-0"
    >
        <template #render="{ props, children, state }">
            <span
                class="relative rounded-(--cell-radius) border border-input has-focus:border-ring has-focus:ring-3 has-focus:ring-ring/50"
            >
                <select v-bind="props">
                    <component :is="children" />
                </select>
                <span
                    aria-hidden="true"
                    class="flex h-6 items-center gap-1 rounded-(--cell-radius) pe-1 ps-1.5 text-sm font-medium select-none [&>svg]:size-3.5 [&>svg]:text-muted-foreground"
                >
                    {{ state.options.find((option) => option.value === state.value)?.label ?? state.value }}
                    <ChevronDownIcon class="size-4" />
                </span>
            </span>
        </template>
    </component>
</template>
