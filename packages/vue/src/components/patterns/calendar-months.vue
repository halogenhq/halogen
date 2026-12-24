<script setup lang="ts">
import { ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import {
    CalendarGrid,
    CalendarHeading,
    CalendarMonthSelect,
    CalendarNext,
    CalendarPrevious,
    CalendarWeekday,
    CalendarWeekdays,
    CalendarWeeks,
    CalendarYearSelect,
} from '@ui-sdk/vue/calendar';
import type { HTMLAttributes } from 'vue';
import { buttonVariants } from '@/components/ui/button';
import { CalendarDay } from '@/components/ui/calendar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A date picker's calendar: its month and year, each a choice of its own, with Previous and Next around them, worded in
// the panel's language, and the registry's days, each a small control that grows to the coarse pointer's hit size. It
// sits in a date picker's popup, whose root holds the calendar's state.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const t = useTranslator();

const arrow = cn(
    buttonVariants({ variant: 'ghost' }),
    'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50 rtl:[&_svg]:rotate-180',
);
const choices = [
    { of: CalendarMonthSelect, label: 'forms.fields.date.month' },
    { of: CalendarYearSelect, label: 'forms.fields.date.year' },
] as const;
</script>

<template>
    <div
        data-slot="calendar"
        :class="cn('relative w-fit p-2', className)"
        :style="{ '--cell-size': 'calc(var(--spacing) * 7)', '--cell-radius': 'var(--radius-md)' }"
    >
        <div class="absolute inset-x-2 top-2 flex items-center justify-between gap-1">
            <CalendarPrevious :aria-label="t('forms.fields.date.previous_month')" :class="arrow">
                <ChevronLeftIcon class="size-4 rtl:rotate-180" aria-hidden="true" />
            </CalendarPrevious>
            <CalendarNext :aria-label="t('forms.fields.date.next_month')" :class="arrow">
                <ChevronRightIcon class="size-4 rtl:rotate-180" aria-hidden="true" />
            </CalendarNext>
        </div>
        <div class="mb-4 flex h-(--cell-size) w-full items-center justify-center px-(--cell-size)">
            <!-- Announces the month as it changes. -->
            <CalendarHeading class="sr-only" />
            <!-- The browser's own list, under the text of what it holds. -->
            <component
                :is="choice.of"
                v-for="choice in choices"
                :key="choice.label"
                :aria-label="t(choice.label)"
                class="absolute inset-0 cursor-pointer appearance-none bg-popover opacity-0"
            >
                <template #render="{ props, children, state }">
                    <span
                        class="relative rounded-(--cell-radius) border border-transparent hover:bg-accent has-focus-visible:border-ring has-focus-visible:ring-3 has-focus-visible:ring-ring/50"
                    >
                        <span
                            aria-hidden="true"
                            class="flex h-[calc(var(--cell-size)-2px)] items-center ps-0.5 text-sm font-medium select-none"
                        >
                            {{ state.options.find((option) => option.value === state.value)?.label ?? state.value }}
                            <ChevronDownIcon class="size-3 text-muted-foreground" />
                        </span>
                        <select v-bind="props">
                            <component :is="children" />
                        </select>
                    </span>
                </template>
            </component>
        </div>
        <CalendarGrid class="w-full border-collapse">
            <CalendarWeekdays v-slot="{ index }" class="[&>tr]:flex">
                <CalendarWeekday
                    v-slot="{ state }"
                    :index="index"
                    class="flex-1 rounded-(--cell-radius) text-xs font-normal text-muted-foreground select-none"
                >
                    {{ state.label.slice(0, 2) }}
                </CalendarWeekday>
            </CalendarWeekdays>
            <CalendarWeeks v-slot="{ cell }" class="[&>tr]:mt-2 [&>tr]:flex [&>tr]:w-full [&>tr>td]:flex-1">
                <CalendarDay :value="cell.date" />
            </CalendarWeeks>
        </CalendarGrid>
    </div>
</template>
