<script setup lang="ts">
import type { DateTimePicker, TimePicker } from '@halogenhq/core';
import { steppedTimes, withSeconds } from '@halogenhq/core/date-time';
import { computed } from 'vue';
import TimeBox from '@/components/fields/time-box.vue';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { component, label, id, value } = defineProps<{
    component: TimePicker | DateTimePicker;
    label: string;
    id?: string;
    value: string | null;
    describedBy?: string;
    invalid: boolean;
    disabled: boolean;
}>();
const emit = defineEmits<{ change: [time: string | null]; blur: [] }>();
const t = useTranslator();
const locale = useFormattingLocale();

const name = computed(() => (id ? undefined : t('forms.fields.date.time', { label })));
const digits = computed(() => (component.withoutSeconds ? 5 : 8));
const bounds = computed(() =>
    'minTime' in component || 'maxTime' in component ? { min: component.minTime, max: component.maxTime } : {},
);

const current = computed(() => (value === null ? null : withSeconds(value)));
const items = computed(() => {
    if (!component.minutesStep) return null;
    const times = steppedTimes(component.minutesStep, bounds.value.min, bounds.value.max);
    const clock = new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', timeZone: 'UTC' });
    const shown = current.value === null || times.includes(current.value) ? times : [current.value, ...times].sort();
    return shown.map((time) => ({ value: time, label: clock.format(Date.parse(`1970-01-01T${time}Z`)) }));
});
</script>

<template>
    <Select
        v-if="items"
        virtual-focus
        :items="items"
        :value="current"
        :required="component.required"
        :disabled="disabled"
        :read-only="component.readOnly ?? undefined"
        @value-change="(time: string | null) => emit('change', time)"
    >
        <!-- A definite width, which a range's end counts when it sizes its row, unlike a percentage. It is important over
        the registry's fit, which its merge keeps beside a name it doesn't know, and a field's full width for its
        children. -->
        <SelectTrigger
            :id="id"
            :aria-label="name"
            :aria-invalid="invalid"
            :aria-describedby="describedBy"
            class="w-28! max-w-full tabular-nums"
            @blur="emit('blur')"
        >
            <SelectValue :placeholder="t('forms.fields.date.time_placeholder')" />
        </SelectTrigger>
        <SelectContent>
            <SelectGroup>
                <SelectItem v-for="item in items" :key="item.value" :value="item.value" class="tabular-nums">
                    {{ item.label }}
                </SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
    <TimeBox
        v-else
        :id="id"
        :locale="locale"
        :aria-label="id ? label : name"
        :value="value === null ? null : value.slice(0, digits)"
        :granularity="component.withoutSeconds ? 'minute' : 'second'"
        :min="bounds.min?.slice(0, digits)"
        :max="bounds.max?.slice(0, digits)"
        :required="component.required"
        :disabled="disabled"
        :read-only="component.readOnly ?? undefined"
        :invalid="invalid"
        :aria-describedby="describedBy"
        @value-change="(time: string | null) => emit('change', time)"
        @focusout="emit('blur')"
    />
</template>
