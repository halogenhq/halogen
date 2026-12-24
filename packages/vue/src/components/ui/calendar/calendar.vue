<script setup lang="ts">
import { ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import { Calendar as CalendarPrimitive, CalendarNext, CalendarPrevious } from '@ui-sdk/vue/calendar';
import type { HTMLAttributes } from 'vue';
import { buttonVariants, type ButtonVariants } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import CalendarMonth from './calendar-month.vue';

const {
    months = 1,
    showOutsideDays = true,
    captionLayout = 'label',
    buttonVariant = 'ghost',
    weekdayFormat = undefined,
    class: className,
} = defineProps<{
    months?: number;
    showOutsideDays?: boolean;
    captionLayout?: 'label' | 'dropdown';
    buttonVariant?: ButtonVariants['variant'];
    weekdayFormat?: 'narrow' | 'short' | 'long' | 'two-letter';
    class?: HTMLAttributes['class'];
}>();

const classes =
    'group/calendar w-fit bg-background p-2 [--cell-radius:var(--radius-md)] [--cell-size:--spacing(7)] in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent';
const stepClasses = 'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50';
</script>

<template>
    <CalendarPrimitive
        :months="months"
        :show-outside-days="showOutsideDays"
        :weekday-format="weekdayFormat"
        :class="cn(classes, className)"
    >
        <slot>
            <div class="relative flex flex-col gap-4 md:flex-row">
                <div class="absolute inset-x-0 top-0 flex w-full items-center justify-between gap-1">
                    <CalendarPrevious :class="cn(buttonVariants({ variant: buttonVariant }), stepClasses)"
                        ><ChevronLeftIcon class="rtl:rotate-180 size-4"
                    /></CalendarPrevious>
                    <CalendarNext :class="cn(buttonVariants({ variant: buttonVariant }), stepClasses)"
                        ><ChevronRightIcon class="rtl:rotate-180 size-4"
                    /></CalendarNext>
                </div>
                <CalendarMonth
                    v-for="offset in months"
                    :key="offset"
                    :offset="offset - 1"
                    :months="months"
                    :caption-layout="captionLayout"
                    :short-weekdays="weekdayFormat === undefined"
                />
            </div>
        </slot>
    </CalendarPrimitive>
</template>
