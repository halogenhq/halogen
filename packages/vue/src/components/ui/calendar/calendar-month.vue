<script setup lang="ts">
import { CalendarGrid, CalendarHeading, CalendarWeekday, CalendarWeekdays, CalendarWeeks } from '@ui-sdk/vue/calendar';
import { cn } from '@/lib/cn';
import CalendarDay from './calendar-day.vue';
import CalendarDropdown from './calendar-dropdown.vue';

const { offset, months, captionLayout, shortWeekdays } = defineProps<{
    offset: number;
    months: number;
    captionLayout: 'label' | 'dropdown';
    shortWeekdays: boolean;
}>();
</script>

<template>
    <CalendarGrid :offset="offset" class="w-full border-collapse">
        <template #default="{ state: grid }">
            <caption class="mb-4">
                <div class="flex h-(--cell-size) w-full items-center justify-center px-(--cell-size)">
                    <span
                        v-if="captionLayout === 'dropdown' && offset === 0"
                        class="flex h-(--cell-size) w-full items-center justify-center gap-1.5 text-sm font-medium"
                    >
                        <CalendarDropdown kind="month" />
                        <CalendarDropdown kind="year" />
                    </span>
                    <CalendarHeading
                        v-else-if="offset === 0"
                        :class="cn('text-sm font-medium select-none', months > 1 && 'sr-only')"
                    />
                    <span
                        v-if="months > 1 && captionLayout === 'label'"
                        aria-hidden="true"
                        class="text-sm font-medium select-none"
                        >{{ grid.label }}</span
                    >
                </div>
            </caption>
            <CalendarWeekdays v-slot="{ index }" class="[&>tr]:flex">
                <CalendarWeekday
                    :index="index"
                    class="flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none"
                >
                    <template v-if="shortWeekdays" #default="{ state }">{{ state.label.slice(0, 2) }}</template>
                </CalendarWeekday>
            </CalendarWeekdays>
            <CalendarWeeks v-slot="{ cell }" class="[&>tr]:mt-2 [&>tr]:flex [&>tr]:w-full [&>tr>td]:flex-1">
                <CalendarDay :value="cell.date" />
            </CalendarWeeks>
        </template>
    </CalendarGrid>
</template>
