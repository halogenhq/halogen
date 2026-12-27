<script lang="ts">
import { RANGE_LABELS } from '@halogenhq/core/date-filter';
</script>

<script setup lang="ts">
import {
    DATE_RANGES,
    dateRange,
    joinEnd,
    namedRange,
    splitEnd,
    toDateRange,
    todayIn,
} from '@halogenhq/core/date-filter';
import type { DateRange } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { CalendarIcon, CheckIcon } from '@lucide/vue';
import { firstDayOfWeek } from '@ui-sdk/core/date';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerTrigger,
    type DatePickerValue,
} from '@ui-sdk/vue/date-picker';
import { computed, useId, useTemplateRef } from 'vue';
import { DateInput, POPUP } from '@/components/fields/date-time-picker';
import TimeBox from '@/components/fields/time-box.vue';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';
import { Button } from '@/components/patterns/button';
import CalendarMonths from '@/components/patterns/calendar-months.vue';
import { Field, FieldLabel } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The calendar picks both ends, so a range that the query string leaves open at one shows in the filter's chip alone.
const { filter, value, labelId } = defineProps<FilterProps<FilterOf<'DateFilter'>>>();
const emit = defineEmits<FilterEmits>();

const t = useTranslator();
const timeZone = useTimeZone();
const locale = useFormattingLocale();
const controller = createDatePickerController();
const row = useTemplateRef('row');
const id = useId();
const today = computed(() => todayIn(timeZone.value));
const range = computed(() => {
    const [from, until] = dateRange(value, today.value, firstDayOfWeek(locale.value)).map(splitEnd);
    return { from, until };
});
const picked = computed<DatePickerValue>(() => {
    const { from, until } = range.value;
    return from.date && until.date ? [from.date, until.date] : null;
});
const named = computed(() => namedRange(value));
const hasTime = computed(() => filter.time === true);
// Each end is named by a label of its own, as a form's From and To are, not by its placeholder.
const ends = computed(() => [
    {
        end: range.value.from,
        isEnd: false,
        id: `${id}-from`,
        label: t('table.filters.date.from'),
        timeLabel: t('table.filters.date.from_time'),
    },
    {
        end: range.value.until,
        isEnd: true,
        id: `${id}-until`,
        label: t('table.filters.date.until'),
        timeLabel: t('table.filters.date.until_time'),
    },
]);

function changeDates(next: DatePickerValue) {
    const [start, last] = Array.isArray(next) ? next : [null, null];
    const { from, until } = range.value;
    emit('change', toDateRange(joinEnd(start, from.time), joinEnd(last, until.time)));
}

function chooseRange(next: DateRange) {
    emit('change', next);
    controller.close();
}

function changeTime(isEnd: boolean, time: string | null) {
    const { from, until } = range.value;
    const start = joinEnd(from.date, isEnd ? from.time : time);
    const last = joinEnd(until.date, isEnd ? time : until.time);
    emit('change', toDateRange(start, last));
}
</script>

<template>
    <DatePicker
        :locale="locale"
        mode="range"
        :value="picked"
        :today="today"
        :controller="controller"
        @value-change="changeDates"
    >
        <div class="@container/date-filter">
            <div
                ref="row"
                role="group"
                :aria-labelledby="labelId"
                :class="cn('flex flex-col gap-2', hasTime ? '@lg/date-filter:flex-row' : '@xs/date-filter:flex-row')"
            >
                <Field v-for="part in ends" :key="part.id" class="min-w-0 flex-1">
                    <FieldLabel :for="part.id">{{ part.label }}</FieldLabel>
                    <div class="flex min-w-0 gap-2">
                        <InputGroup class="flex-1">
                            <DateInput :id="part.id" :end="part.isEnd" />
                            <InputGroupAddon align="inline-end">
                                <!-- The picker's trigger is one part, the start's; the end's opens it too. -->
                                <InputGroupButton
                                    v-if="part.isEnd"
                                    size="icon-xs"
                                    aria-haspopup="dialog"
                                    :aria-label="t('forms.fields.date.choose', { label: part.label })"
                                    @click="controller.toggle()"
                                >
                                    <CalendarIcon aria-hidden="true" />
                                </InputGroupButton>
                                <DatePickerTrigger
                                    v-else
                                    :aria-label="t('forms.fields.date.choose', { label: part.label })"
                                >
                                    <template #render="{ props, children }">
                                        <InputGroupButton size="icon-xs" variant="ghost" v-bind="props">
                                            <component :is="children" />
                                        </InputGroupButton>
                                    </template>
                                    <CalendarIcon aria-hidden="true" />
                                </DatePickerTrigger>
                            </InputGroupAddon>
                        </InputGroup>
                        <TimeBox
                            v-if="hasTime"
                            :locale="locale"
                            :aria-label="part.timeLabel"
                            granularity="minute"
                            :value="part.end.time"
                            :disabled="!part.end.date"
                            @value-change="(time: string | null) => changeTime(part.isEnd, time)"
                        />
                    </div>
                </Field>
            </div>
        </div>
        <DatePickerContent
            :anchor="row"
            :class="cn(POPUP, 'flex max-h-(--available-height) flex-col gap-2 overflow-y-auto p-2 sm:flex-row')"
        >
            <div
                role="group"
                :aria-label="t('table.filters.date.presets')"
                class="flex flex-wrap gap-1 sm:grid sm:w-72 sm:grid-flow-col sm:grid-cols-2 sm:grid-rows-8 sm:border-e sm:pe-2"
            >
                <Button
                    v-for="option in DATE_RANGES"
                    :key="option"
                    variant="ghost"
                    size="sm"
                    :aria-pressed="option === named"
                    class="group/range justify-between aria-pressed:font-medium"
                    @click="chooseRange(option)"
                >
                    {{ t(RANGE_LABELS[option]) }}
                    <CheckIcon aria-hidden="true" class="invisible group-aria-pressed/range:visible" />
                </Button>
            </div>
            <CalendarMonths />
        </DatePickerContent>
    </DatePicker>
</template>
