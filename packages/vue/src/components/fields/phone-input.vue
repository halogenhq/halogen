<script setup lang="ts">
import { errorId, textValue, type PhoneInput } from '@halogenhq/core';
import { formatPhone, movePhone, readPhone } from '@halogenhq/core/phone';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import PhoneCountry from '@/components/fields/phone-country.vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { useTypedText } from '@/components/fields/use-typed-text';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';

// The input keeps what the user types as it is, so that the caret never jumps, and groups the digits once they leave it.
const { component, value } = defineProps<ControlProps<PhoneInput>>();
const emit = defineEmits<ControlEmits>();

// What the user typed and chose.
const { text: shown, write } = useTypedText(() => value, show);
const text = computed(() => shown.value.text);
const country = computed(() => shown.value.country);
const group = useTemplateRef<ComponentPublicInstance>('group');

function show(stored: FormDataConvertible): { text: string; country: string | null } {
    const number = typeof stored === 'string' ? stored : '';
    const { country } = readPhone(number, component.defaultCountry ?? null);
    return { text: formatPhone(number, component.format, country) ?? number, country };
}

function type(next: string) {
    const read = readPhone(next, country.value);
    const written = textValue(component, read.value);
    write({ text: next, country: read.country }, written);
    emit('change', written);
}

function settle() {
    const grouped = formatPhone(text.value, component.format, country.value);
    if (grouped) write({ text: grouped, country: country.value }, value);
    emit('blur');
}

function move(next: string) {
    const moved = movePhone(text.value, next);
    const { value: number } = readPhone(moved, next);
    const written = textValue(component, number);
    write({ text: formatPhone(number, component.format, next) ?? moved, country: next }, written);
    emit('change', written);
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <InputGroup ref="group" :aria-disabled="disabled || undefined">
            <InputGroupAddon align="inline-start">
                <PhoneCountry
                    :countries="component.countries"
                    :country="country"
                    :with-calling-code="component.format === 'national'"
                    :locked="disabled || !!component.readOnly"
                    :anchor="elementOf(group) ?? undefined"
                    @change="move"
                />
            </InputGroupAddon>
            <InputGroupInput
                :id="id"
                :name="component.name"
                type="tel"
                dir="ltr"
                :value="text"
                :required="component.required"
                :disabled="disabled"
                :read-only="component.readOnly ?? undefined"
                :placeholder="component.placeholder ?? undefined"
                :autocomplete="component.autocomplete ?? 'tel'"
                class="tabular-nums rtl:text-end"
                :aria-invalid="!!error"
                :aria-describedby="ariaDescribedBy"
                @value-change="type"
                @blur="settle"
            />
        </InputGroup>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
