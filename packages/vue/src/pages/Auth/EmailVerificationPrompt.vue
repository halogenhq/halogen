<script setup lang="ts">
import { translator, type AuthEmailVerificationPromptProps, type SharedProps } from '@halogenhq/core';
import { Form } from '@inertiajs/vue3';
import { AuthLinkButton } from '@/components/auth-link';
import SubmitButton from '@/components/submit-button.vue';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';
import { usePanel } from '@/lib/panel-context';
import type { PageLayout } from '@/types';

// A user whose email isn't verified sees this instead of the panel.
defineOptions({
    layout: (props: AuthEmailVerificationPromptProps & SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.email_verification.title'),
                description: t('auth.email_verification.description', { email: props.email }),
            },
        ];
    },
});
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <Form v-slot="{ processing }" :action="`${panel.path}/verify-email`" method="post">
        <SubmitButton :pending="processing" class="w-full">{{ t('auth.email_verification.resend') }}</SubmitButton>
    </Form>
    <AuthLinkButton @click="logOut(panel.path)">{{ t('layout.user_menu.logout') }}</AuthLinkButton>
</template>
