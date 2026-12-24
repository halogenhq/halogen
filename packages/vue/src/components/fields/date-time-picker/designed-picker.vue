<script setup lang="ts">
import { errorId, type DateTimePicker } from '@halogenhq/core';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import TimeControl from '@/components/fields/time-control.vue';
import { Field, FieldError } from '@/components/ui/field';
import CalendarPicker from './calendar-picker.vue';
import { describedByAll, usePickerParts, usePickerZone, useZoneNote } from './parts';
import ZoneNote from './zone-note.vue';

const { component, value, id, ariaDescribedBy } = defineProps<ControlProps<DateTimePicker>>();
const emit = defineEmits<ControlEmits>();

const zone = usePickerZone(() => component);
const { parts, change } = usePickerParts(
    () => component,
    () => value,
    (next) => emit('change', next),
    () => zone.value,
);
const note = useZoneNote(
    () => component,
    () => parts.value,
    () => zone.value,
    () => id,
);
const labelInside = useLabelInside(() => component);
const describedBy = computed(() => describedByAll(note.value.zoneId, ariaDescribedBy));
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading v-if="!labelInside" :id="id" :component="component" />
        <!-- The date, the time and the zone sit in a row that wraps in a narrow column, such as an aside's. -->
        <div data-slot="date-time" class="flex flex-wrap items-center gap-2">
            <CalendarPicker
                :id="id"
                :component="component"
                :label="component.label"
                :label-inside="labelInside"
                :value="parts.date"
                :described-by="describedBy"
                :invalid="!!error"
                :disabled="disabled"
                :zone="zone"
                @change="(date) => change({ ...parts, date })"
                @blur="emit('blur')"
            />
            <TimeControl
                v-if="!component.withoutTime"
                :component="component"
                :label="component.label"
                :value="parts.time"
                :described-by="describedBy"
                :invalid="!!error"
                :disabled="disabled"
                @change="(time) => change({ ...parts, time })"
                @blur="emit('blur')"
            />
            <ZoneNote v-if="note.offset" :id="note.zoneId!" :offset="note.offset" />
        </div>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
