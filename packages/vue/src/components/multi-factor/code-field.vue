<script setup lang="ts">
import type { OneTimeCodeInput } from '@halogenhq/core';
import { computed, ref } from 'vue';
import FieldFrame from '@/components/fields/field-frame.vue';
import OneTimeCodeInputField from '@/components/fields/one-time-code-input.vue';
import { useTranslator } from '@/lib/i18n';

// `code` in the form, which phones and password managers fill, and which submits the form once the last digit is in.
const { length, error, disabled } = defineProps<{ length: number; error?: string; disabled: boolean }>();
const t = useTranslator();
const code = ref('');
const component = computed((): OneTimeCodeInput => ({
    name: 'code',
    label: t('auth.multi_factor.code'),
    required: true,
    withoutRequiredMark: true,
    length,
    submitOnCompletion: true,
    autofocus: true,
}));
</script>

<template>
    <FieldFrame id="mfa-code" :component="component" :value="code" :error="error" :disabled="disabled">
        <OneTimeCodeInputField
            id="mfa-code"
            :component="component"
            :value="code"
            :error="error"
            :disabled="disabled"
            @change="(value) => (code = value == null ? '' : String(value))"
        />
    </FieldFrame>
</template>
