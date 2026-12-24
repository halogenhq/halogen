<script setup lang="ts">
import {
    failed,
    translator,
    withoutRequiredMarks,
    type AuthRequestPasswordResetProps,
    type SharedProps,
} from '@halogenhq/core';
import { ref } from 'vue';
import { AuthLink } from '@/components/auth-link';
import FormRenderer from '@/components/form/form-renderer.vue';
import PasswordResetSent from '@/components/password-reset-sent.vue';
import { RenderHook } from '@/components/render-hook';
import SubmitButton from '@/components/submit-button.vue';
import { FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import type { PageLayout } from '@/types';

defineOptions({
    layout: (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.password_reset.request.title'),
                description: t('auth.password_reset.request.description', {
                    login: t('auth.login.fields.email').toLowerCase(),
                }),
            },
        ];
    },
});
const { form, url, loginUrl } = defineProps<AuthRequestPasswordResetProps>();
const t = useTranslator();
const store = useFormStore(() => ({ components: withoutRequiredMarks(form.components), operation: 'create' }));
const processing = useFormSelector(store, (form) => form.processing);
const sentTo = ref<string>();

const send = (onSent?: () => void) =>
    store.submit('post', url, {
        onSuccess: (page) => {
            if (failed(page)) return;
            sentTo.value = String(store.getSnapshot().values.email ?? '');
            onSent?.();
        },
    });
</script>

<template>
    <PasswordResetSent
        v-if="sentTo !== undefined"
        :store="store"
        :email="sentTo"
        :login-url="loginUrl"
        :send="send"
        @change-address="sentTo = undefined"
    />
    <template v-else>
        <RenderHook hook="requestPasswordResetFormBefore" />
        <form novalidate @submit.prevent="send()">
            <FieldGroup>
                <FormRenderer :store="store" :resource-url="url" :columns="form.columns" />
                <SubmitButton :pending="processing" class="w-full">
                    {{ t('auth.password_reset.request.action') }}
                </SubmitButton>
                <AuthLink :href="loginUrl">{{ t('auth.password_reset.request.back') }}</AuthLink>
            </FieldGroup>
        </form>
        <RenderHook hook="requestPasswordResetFormAfter" />
    </template>
</template>
