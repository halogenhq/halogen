<script setup lang="ts">
import { translator, withoutRequiredMarks, type AuthRegisterProps, type SharedProps } from '@halogenhq/core';
import { Link, router } from '@inertiajs/vue3';
import { AUTH_LINK } from '@/components/auth-link';
import FormRenderer from '@/components/form/form-renderer.vue';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import type { PageLayout } from '@/types';

// A sign-up that goes through leads to the email verification prompt or to the panel.
defineOptions({
    layout: (props: SharedProps): PageLayout => [AuthLayout, { title: translator(props)('auth.registration.title') }],
});
const { form, url, loginUrl } = defineProps<AuthRegisterProps>();
const t = useTranslator();
const store = useFormStore(() => ({ components: withoutRequiredMarks(form.components), operation: 'create' }));
const processing = useFormSelector(store, (form) => form.processing);
const submit = () => store.submit('post', url, { onSuccess: () => router.flushAll() });
</script>

<template>
    <form novalidate @submit.prevent="submit">
        <FieldGroup>
            <FormRenderer :store="store" :resource-url="url" :columns="form.columns" />
            <SubmitButton :pending="processing" class="w-full">{{ t('auth.registration.action') }}</SubmitButton>
        </FieldGroup>
    </form>
    <FieldDescription class="text-center nth-last-2:mt-0">
        {{ t('auth.registration.have_account') }}
        <Link :href="loginUrl" :class="AUTH_LINK">{{ t('auth.registration.log_in') }}</Link>
    </FieldDescription>
</template>
