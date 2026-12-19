<script setup lang="ts">
import { CalendarDay as CalendarDayPrimitive, type CalendarDayState } from '@ui-sdk/vue/calendar';
import type { HTMLAttributes } from 'vue';
import { buttonVariants } from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';

const { class: className, value } = defineProps<{ class?: HTMLAttributes['class']; value: string }>();

const classes = [
    'group/day relative aspect-square h-full w-full rounded-(--cell-radius) p-0 text-center outline-none select-none',
    '[&:first-child[data-selected]>span]:rounded-s-(--cell-radius) [&:last-child[data-selected]>span]:rounded-e-(--cell-radius)',
    'data-today:rounded-(--cell-radius) data-today:bg-muted data-today:text-foreground data-today:data-[selected]:rounded-none',
    'data-range-start:isolate data-range-start:z-0 data-range-start:rounded-s-(--cell-radius) data-range-start:bg-muted data-range-start:after:absolute data-range-start:after:inset-y-0 data-range-start:after:end-0 data-range-start:after:w-4 data-range-start:after:bg-muted',
    'data-range-middle:rounded-none',
    'data-range-end:isolate data-range-end:z-0 data-range-end:rounded-e-(--cell-radius) data-range-end:bg-muted data-range-end:after:absolute data-range-end:after:inset-y-0 data-range-end:after:start-0 data-range-end:after:w-4 data-range-end:after:bg-muted',
    'data-outside:text-muted-foreground',
    'data-unavailable:line-through data-disabled:text-muted-foreground data-disabled:opacity-50',
];
const buttonClasses = cn(
    buttonVariants({ variant: 'ghost', size: 'icon' }),
    'relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) flex-col gap-1 border-0 leading-none font-normal group-focus-visible/day:relative group-focus-visible/day:z-10 group-focus-visible/day:border-ring group-focus-visible/day:ring-[3px] group-focus-visible/day:ring-ring/50 data-[range-end=true]:rounded-(--cell-radius) data-[range-end=true]:rounded-e-(--cell-radius) data-[range-end=true]:bg-primary data-[range-end=true]:text-primary-foreground data-[range-middle=true]:rounded-none data-[range-middle=true]:bg-muted data-[range-middle=true]:text-foreground data-[range-start=true]:rounded-(--cell-radius) data-[range-start=true]:rounded-s-(--cell-radius) data-[range-start=true]:bg-primary data-[range-start=true]:text-primary-foreground data-[selected-single=true]:bg-primary data-[selected-single=true]:text-primary-foreground dark:hover:text-foreground [&>span]:text-xs [&>span]:opacity-70',
);

const isRange = (state: CalendarDayState) => state.rangeStart || state.rangeEnd || state.inRange;
const isMiddle = (state: CalendarDayState) => state.inRange && !state.rangeStart && !state.rangeEnd;
</script>

<template>
    <CalendarDayPrimitive :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="{ state }">
            <span
                :data-selected-single="state.selected && !isRange(state)"
                :data-range-start="state.rangeStart"
                :data-range-end="state.rangeEnd"
                :data-range-middle="isMiddle(state)"
                :class="buttonClasses"
            >
                <slot :state="state">{{ state.label }}</slot>
            </span>
        </template>
    </CalendarDayPrimitive>
</template>
