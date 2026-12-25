<script setup lang="ts">
import { errorId, type DateTimePicker } from '@halogenhq/core';
import { nativeText, toWire } from '@halogenhq/core/date-time';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { useTypedText } from '@/components/fields/use-typed-text';
import Icon from '@/components/icon.vue';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { describedByAll, INPUT_WIDTH, inputWidth, usePickerZone, useZoneNote } from './parts';
import ZoneNote from './zone-note.vue';

const { component, value, id, ariaDescribedBy, error, disabled } = defineProps<ControlProps<DateTimePicker>>();
const emit = defineEmits<ControlEmits>();

const zoneless = computed(() => !!(component.withoutTime || component.withoutTimezone));
const zone = usePickerZone(() => component);
const length = computed(() => (component.withoutSeconds ? 16 : 19));
const { text, write } = useTypedText(
    () => value,
    (wire) => nativeText(typeof wire === 'string' ? wire : '', component, zone.value, length.value),
);
const note = useZoneNote(
    () => component,
    () => ({ date: text.value.slice(0, 10) || null, time: text.value.slice(11) || null }),
    () => zone.value,
    () => id,
);

const bound = (day: string, time: string) => (component.withoutTime ? day : `${day}T${time}`.slice(0, length.value));
const control = computed(() => ({
    id,
    name: component.name,
    type: component.withoutTime ? 'date' : 'datetime-local',
    step: component.withoutTime ? undefined : component.withoutSeconds ? 60 : 1,
    min: component.minDate ? bound(component.minDate, '00:00:00') : undefined,
    max: component.maxDate ? bound(component.maxDate, '23:59:59') : undefined,
    required: component.required,
    disabled,
    readOnly: component.readOnly ?? undefined,
    value: text.value,
    'aria-invalid': !!error,
    'aria-describedby': describedByAll(note.value.zoneId, ariaDescribedBy),
}));
const box = computed(() => (component.withoutTime ? INPUT_WIDTH : 'max-w-96'));

function type(typed: string) {
    const next = toWire(typed, zoneless.value, zone.value) || null;
    write(typed, next);
    emit('change', next);
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <div
            class="flex flex-wrap items-center gap-2"
            :style="component.withoutTime ? inputWidth(component) : undefined"
        >
            <InputGroup
                v-if="component.prefixIcon || component.suffixIcon"
                :aria-disabled="disabled || undefined"
                :class="box"
            >
                <InputGroupInput v-bind="control" class="dark:scheme-dark" @value-change="type" @blur="emit('blur')" />
                <InputGroupAddon v-if="component.prefixIcon" align="inline-start">
                    <Icon :name="component.prefixIcon" aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupAddon v-if="component.suffixIcon" align="inline-end">
                    <Icon :name="component.suffixIcon" aria-hidden="true" />
                </InputGroupAddon>
            </InputGroup>
            <Input
                v-else
                v-bind="control"
                :class="cn('dark:scheme-dark', box)"
                @value-change="type"
                @blur="emit('blur')"
            />
            <ZoneNote v-if="note.offset" :id="note.zoneId!" :offset="note.offset" />
        </div>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
