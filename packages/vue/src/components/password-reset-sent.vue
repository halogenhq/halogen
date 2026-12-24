<script setup lang="ts">
import type { FormStore } from '@halogenhq/core';
import { resetLayoutProps, setLayoutProps } from '@inertiajs/vue3';
import { onMounted, ref, useTemplateRef, watchPostEffect } from 'vue';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';

// The same words whether or not an account matches, so that the page doesn't tell who has one. The form's values go
// again as they are, and what the server refuses of them, such as a third request in a minute, shows here.
const { store, send } = defineProps<{
    store: FormStore;
    email: string;
    loginUrl: string;
    send: (onSent: () => void) => void;
}>();
const emit = defineEmits<{ changeAddress: [] }>();
const t = useTranslator();
const processing = useFormSelector(store, (form) => form.processing);
const error = useFormSelector(store, (form) => Object.values(form.errors)[0]);
const resent = ref(false);
const answer = useTemplateRef('answer');
// The form took the focus with it.
onMounted(() => elementOf(answer.value)?.focus());
watchPostEffect((onCleanup) => {
    setLayoutProps({ title: t('auth.password_reset.sent.title'), description: undefined });
    onCleanup(() => resetLayoutProps());
});

function resend() {
    resent.value = false;
    send(() => (resent.value = true));
}
</script>

<template>
    <FieldGroup>
        <FieldDescription ref="answer" tabindex="-1" class="wrap-anywhere outline-none">
            {{ t('auth.password_reset.sent.description', { email }) }}
        </FieldDescription>
        <div class="flex flex-col gap-2">
            <SubmitButton type="button" variant="outline" :pending="processing" class="w-full" @click="resend">
                {{ t('auth.password_reset.sent.resend') }}
            </SubmitButton>
            <FieldError>{{ error }}</FieldError>
            <FieldDescription role="status" class="empty:sr-only">{{
                resent ? t('auth.password_reset.sent.resent') : ''
            }}</FieldDescription>
        </div>
        <AuthLinkButton @click="emit('changeAddress')">{{ t('auth.password_reset.sent.change') }}</AuthLinkButton>
        <AuthLink :href="loginUrl">{{ t('auth.password_reset.request.back') }}</AuthLink>
    </FieldGroup>
</template>
