<script setup lang="ts">
import { errorId, textValue, type OneTimeCodeInput } from '@halogenhq/core';
import { computed, watch } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Field, FieldError } from '@/components/ui/field';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { useFocusOnMount } from '@/lib/use-focus-on-mount';

// With `submitOnCompletion` the form submits after the store holds the whole code.
const { component, value, id } = defineProps<ControlProps<OneTimeCodeInput>>();
const emit = defineEmits<ControlEmits>();

const code = computed(() => (value == null ? '' : String(value)));
let completed = false;

watch(
    code,
    (text) => {
        if (!completed || text.length !== component.length) return;
        completed = false;
        (document.getElementById(id) as HTMLInputElement | null)?.form?.requestSubmit();
    },
    { flush: 'post' },
);
useFocusOnMount(() => component.autofocus && id);
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <InputOTP
            :id="id"
            :name="component.name"
            :required="component.required"
            :disabled="disabled"
            :read-only="component.readOnly ?? undefined"
            v-bind="component.autofocus ? { autofocus: true } : {}"
            :max-length="component.length"
            pattern="digits"
            auto-complete="one-time-code"
            :value="code"
            :aria-invalid="!!error"
            :aria-describedby="ariaDescribedBy"
            class="w-full"
            @value-change="(next: string) => emit('change', textValue(component, next))"
            @value-commit="completed = !!component.submitOnCompletion"
            @blur="emit('blur')"
        >
            <InputOTPGroup v-for="index in component.length" :key="index" class="max-w-14 min-w-0 flex-1">
                <InputOTPSlot
                    :index="index - 1"
                    :aria-invalid="!!error || undefined"
                    class="h-12 w-full text-xl font-medium pointer-coarse:h-13"
                />
            </InputOTPGroup>
        </InputOTP>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
