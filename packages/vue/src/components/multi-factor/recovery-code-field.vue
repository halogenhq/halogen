<script setup lang="ts">
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

const { error, disabled } = defineProps<{ error?: string; disabled: boolean }>();
const t = useTranslator();
</script>

<template>
    <Field :data-invalid="!!error">
        <FieldLabel for="mfa-recovery-code">{{ t('auth.multi_factor.recovery_code') }}</FieldLabel>
        <Input
            id="mfa-recovery-code"
            name="recovery_code"
            autocomplete="off"
            :spellcheck="false"
            autofocus
            required
            :disabled="disabled"
            :aria-invalid="!!error"
            class="font-mono"
        />
        <FieldError>{{ error }}</FieldError>
    </Field>
</template>
