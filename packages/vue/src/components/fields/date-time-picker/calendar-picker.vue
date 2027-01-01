<script setup lang="ts">
import type { DateTimePicker } from '@halogenhq/core';
import { calendarProps } from '@halogenhq/core/date-time';
import { CalendarIcon } from '@lucide/vue';
import { DatePicker, DatePickerContent, DatePickerTrigger } from '@ui-sdk/vue/date-picker';
import { useTemplateRef, type ComponentPublicInstance } from 'vue';
import { InsideLabel } from '@/components/fields/field-label';
import Icon from '@/components/icon.vue';
import CalendarMonths from '@/components/patterns/calendar-months.vue';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import DateInput from './date-input.vue';
import { INPUT_WIDTH, inputWidth, POPUP } from './parts';

defineProps<{
    component: DateTimePicker;
    id: string;
    label: string;
    labelInside: boolean;
    value: string | null;
    describedBy?: string;
    invalid: boolean;
    disabled: boolean;
    zone: string;
}>();
const emit = defineEmits<{ change: [date: string | null]; blur: [] }>();
const t = useTranslator();
const locale = useFormattingLocale();
const group = useTemplateRef<ComponentPublicInstance>('group');
</script>

<template>
    <DatePicker
        v-bind="calendarProps(component, zone)"
        :locale="locale"
        :value="value"
        :default-month="value?.slice(0, 7)"
        :disabled="disabled"
        :read-only="component.readOnly ?? undefined"
        @value-change="(next: unknown) => emit('change', typeof next === 'string' ? next : null)"
    >
        <InputGroup ref="group" :class="INPUT_WIDTH" :style="inputWidth(component)">
            <InsideLabel v-if="labelInside" :id="id" :label="label" />
            <DateInput
                :id="id"
                :required="component.required"
                :aria-invalid="invalid"
                :described-by="describedBy"
                @blur="emit('blur')"
            />
            <InputGroupAddon v-if="component.prefixIcon" align="inline-start">
                <Icon :name="component.prefixIcon" aria-hidden="true" />
            </InputGroupAddon>
            <InputGroupAddon align="inline-end">
                <Icon v-if="component.suffixIcon" :name="component.suffixIcon" aria-hidden="true" />
                <DatePickerTrigger :aria-label="t('forms.fields.date.choose', { label })">
                    <template #render="{ props, children }">
                        <InputGroupButton v-bind="props" size="icon-xs" variant="ghost">
                            <component :is="children" />
                        </InputGroupButton>
                    </template>
                    <CalendarIcon aria-hidden="true" />
                </DatePickerTrigger>
            </InputGroupAddon>
        </InputGroup>
        <DatePickerContent :anchor="elementOf(group) ?? undefined" :class="POPUP"><CalendarMonths /></DatePickerContent>
    </DatePicker>
</template>
