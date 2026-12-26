<script setup lang="ts">
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import { useFocusOnMount } from '@/lib/use-focus-on-mount';

const { error, disabled } = defineProps<{ error?: string; disabled: boolean }>();
const t = useTranslator();
useFocusOnMount(() => 'confirm-password');
</script>

<template>
    <Field :data-invalid="!!error">
        <FieldLabel for="confirm-password">{{ t('auth.password_confirmation.fields.password') }}</FieldLabel>
        <Input
            id="confirm-password"
            name="password"
            type="password"
            autocomplete="current-password"
            autofocus
            required
            :disabled="disabled"
            :aria-invalid="!!error"
        />
        <FieldError>{{ error }}</FieldError>
    </Field>
</template>
