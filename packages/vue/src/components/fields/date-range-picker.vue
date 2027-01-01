<script lang="ts">
import type { DateTimePicker } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import type { ControlProps } from '@/components/fields/props';

export type RangeEnd = ControlProps<DateTimePicker> & {
    change: (value: FormDataConvertible) => void;
    blur?: () => void;
};
</script>

<script setup lang="ts">
import { errorId, type DateRangePicker } from '@halogenhq/core';
import { calendarProps } from '@halogenhq/core/date-time';
import { CalendarIcon } from '@lucide/vue';
import { createDatePickerController, DatePicker, DatePickerContent, DatePickerTrigger } from '@ui-sdk/vue/date-picker';
import { computed, ref, useTemplateRef } from 'vue';
import {
    DateInput,
    describedByAll,
    INPUT_WIDTH,
    inputWidth,
    POPUP,
    usePickerParts,
    usePickerZone,
    useZoneNote,
    ZoneNote,
} from '@/components/fields/date-time-picker';
import { FieldHeading, InsideLabel, useLabelInside } from '@/components/fields/field-label';
import TimeControl from '@/components/fields/time-control.vue';
import CalendarMonths from '@/components/patterns/calendar-months.vue';
import { Field, FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// One calendar picks both ends, so a range is whole or empty: a date typed at one end alone writes nothing, and once its
// input is left the other end says that it is empty.
const { component, start, end } = defineProps<{ component: DateRangePicker; start: RangeEnd; end: RangeEnd }>();
const t = useTranslator();
const locale = useFormattingLocale();
const controller = createDatePickerController();
const row = useTemplateRef('row');
const zone = usePickerZone(() => start.component);
const partsOfEnd = (field: () => RangeEnd) =>
    usePickerParts(
        () => field().component,
        () => field().value,
        (next) => field().change(next),
        () => zone.value,
    );
const from = partsOfEnd(() => start);
const to = partsOfEnd(() => end);
const note = useZoneNote(
    () => start.component,
    () => from.parts.value,
    () => zone.value,
    () => start.id,
);
const helperId = computed(() => (component.helperText ? `${start.id}-range-description` : undefined));
const legendId = computed(() => `${start.id}-range`);
const range = computed((): [string, string] | null => {
    const [first, last] = [from.parts.value.date, to.parts.value.date];
    return first !== null && last !== null ? [first, last] : null;
});

// Which ends hold text, read when an input is left or committed with Enter, for the values the range showed then: a
// range that the form resets shows its own ends again.
const shown = computed(() => `${start.value}|${end.value}`);
const typed = ref({ shown: shown.value, start: false, end: false });
const lone = computed(
    () => typed.value.shown === shown.value && range.value === null && typed.value.start !== typed.value.end,
);
function readTyped() {
    const holds = (id: string) => !!row.value?.querySelector<HTMLInputElement>(`#${CSS.escape(id)}`)?.value;
    typed.value = { shown: shown.value, start: holds(start.id), end: holds(end.id) };
}

const startInside = useLabelInside(() => start.component);
const endInside = useLabelInside(() => end.component);
const ends = computed(() =>
    [
        { field: start, picker: from, isEnd: false, labelInside: startInside.value },
        { field: end, picker: to, isEnd: true, labelInside: endInside.value },
    ].map((each) => {
        const { field, isEnd } = each;
        const { label } = field.component;
        const isEmpty = lone.value && (isEnd ? typed.value.start : typed.value.end);
        return {
            ...each,
            parts: each.picker.parts.value,
            // Each end's button is named by its own field, as its input is: the range's label heads both.
            chooseLabel: t('forms.fields.date.choose', { label }),
            error: field.error ?? (isEmpty ? t('forms.fields.date.range_incomplete', { label }) : null),
            describedBy: describedByAll(
                note.value.zoneId,
                helperId.value,
                field.ariaDescribedBy,
                isEmpty && !field.error && errorId(field.id),
            ),
        };
    }),
);

function pick(next: unknown) {
    const [first, last] = Array.isArray(next) ? (next as (string | null)[]) : [null, null];
    from.change({ ...from.parts.value, date: first });
    to.change({ ...to.parts.value, date: last });
}
</script>

<template>
    <FieldSet
        :aria-labelledby="legendId"
        data-halogen-field="DateRangePicker"
        :data-halogen-state="start.error || end.error ? 'invalid' : 'valid'"
        :data-invalid="!!(start.error || end.error)"
        class="gap-2"
    >
        <FieldLegend :id="legendId" variant="label" :class="cn(component.hiddenLabel && 'sr-only')">
            {{ component.label }}
        </FieldLegend>
        <DatePicker
            v-bind="calendarProps(start.component, zone)"
            mode="range"
            :locale="locale"
            :value="range"
            :default-month="from.parts.value.date?.slice(0, 7)"
            :disabled="start.disabled && end.disabled"
            :read-only="start.component.readOnly ?? undefined"
            :controller="controller"
            @value-change="pick"
        >
            <div ref="row" data-slot="date-range" class="flex flex-wrap items-start gap-x-3 gap-y-2">
                <Field
                    v-for="{ field, picker, parts, isEnd, labelInside, chooseLabel, error, describedBy } in ends"
                    :key="field.id"
                    data-halogen-field="DateTimePicker"
                    :data-halogen-state="error ? 'invalid' : 'valid'"
                    :data-invalid="!!error"
                    class="w-auto min-w-0"
                >
                    <FieldHeading v-if="!labelInside" :id="field.id" :component="field.component" />
                    <div data-slot="date-time" class="flex flex-wrap items-center gap-2">
                        <InputGroup :class="INPUT_WIDTH" :style="inputWidth(field.component)">
                            <InsideLabel v-if="labelInside" :id="field.id" :label="field.component.label" />
                            <DateInput
                                :id="field.id"
                                :end="isEnd"
                                :required="field.component.required"
                                :aria-invalid="!!error"
                                :described-by="describedBy"
                                @blur="
                                    readTyped();
                                    field.blur?.();
                                "
                                @keydown.enter="readTyped"
                            />
                            <InputGroupAddon align="inline-end">
                                <!-- The picker's trigger is one part, the start's; the end's opens it too. -->
                                <InputGroupButton
                                    v-if="isEnd"
                                    size="icon-xs"
                                    aria-haspopup="dialog"
                                    :aria-label="chooseLabel"
                                    :disabled="field.disabled"
                                    @click="controller.toggle()"
                                >
                                    <CalendarIcon aria-hidden="true" />
                                </InputGroupButton>
                                <DatePickerTrigger v-else :aria-label="chooseLabel">
                                    <template #render="{ props, children }">
                                        <InputGroupButton v-bind="props" size="icon-xs" variant="ghost">
                                            <component :is="children" />
                                        </InputGroupButton>
                                    </template>
                                    <CalendarIcon aria-hidden="true" />
                                </DatePickerTrigger>
                            </InputGroupAddon>
                        </InputGroup>
                        <TimeControl
                            v-if="!field.component.withoutTime"
                            :component="field.component"
                            :label="field.component.label"
                            :value="parts.time"
                            :described-by="describedBy"
                            :invalid="!!error"
                            :disabled="field.disabled"
                            @change="(time) => picker.change({ ...parts, time })"
                            @blur="field.blur?.()"
                        />
                        <ZoneNote v-if="isEnd && note.offset" :id="note.zoneId!" :offset="note.offset" />
                    </div>
                    <FieldError :id="errorId(field.id)">{{ error }}</FieldError>
                </Field>
            </div>
            <DatePickerContent :anchor="row" :class="POPUP"><CalendarMonths /></DatePickerContent>
        </DatePicker>
        <FieldDescription v-if="component.helperText" :id="helperId">{{ component.helperText }}</FieldDescription>
    </FieldSet>
</template>
