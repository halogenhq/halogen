<script setup lang="ts">
import { translator, type AuthConfirmPasswordProps, type SharedProps } from '@halogenhq/core';
import { confirmationDescription } from '@halogenhq/core/password-confirmation';
import { AuthLink } from '@/components/auth-link';
import { resendCode, useChallengeVisit } from '@/components/multi-factor/challenge-answer';
import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code';
import PasswordConfirmationForm from '@/components/password-confirmation-form.vue';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import type { PageLayout } from '@/types';

type Props = AuthConfirmPasswordProps;

// A logged-in user confirms it's them before a visit that requires it. The server then returns to the page that the
// visit came from, as "Cancel" does.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const t = translator(props);
        const description = confirmationDescription(props);
        return [
            AuthLayout,
            { title: t('auth.password_confirmation.title'), description: description && t(description) },
        ];
    },
});
const confirmation = defineProps<Props>();
const panel = usePanel();
const t = useTranslator();
const recovery = useRecoveryCode();
const { form, send } = useChallengeVisit(() => confirmation.url);
</script>

<template>
    <PasswordConfirmationForm
        v-model:recovery="recovery"
        :confirmation="confirmation"
        :panel-path="panel.path"
        :errors="form.errors"
        :processing="form.processing"
        @send="send"
        @resend="(provider) => resendCode(confirmation.resendUrl, provider)"
    />
    <AuthLink :href="cancelUrl">{{ t('actions.cancel') }}</AuthLink>
</template>
