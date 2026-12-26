<script setup lang="ts">
import { translator, type AuthMultiFactorChallengeProps, type SharedProps } from '@halogenhq/core';
import { challengeDescription } from '@halogenhq/core/password-confirmation';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import Challenge from '@/components/multi-factor/challenge.vue';
import { resendCode, useChallengeVisit } from '@/components/multi-factor/challenge-answer';
import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';
import { usePanel } from '@/lib/panel-context';
import type { PageLayout } from '@/types';

type Props = AuthMultiFactorChallengeProps;

// The second step of a login, or of a session that logged in elsewhere. The way out leads back to the login, or logs
// the session out.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const t = translator(props);
        const description = challengeDescription(props.provider);
        return [
            AuthLayout,
            { title: t('auth.multi_factor.challenge.title'), description: description && t(description) },
        ];
    },
});
const challenge = defineProps<Props>();
const panel = usePanel();
const t = useTranslator();
const recovery = useRecoveryCode();
const { form, send } = useChallengeVisit(() => challenge.url);
</script>

<template>
    <Challenge
        v-model:recovery="recovery"
        :challenge="challenge"
        :errors="form.errors"
        :processing="form.processing"
        :submit="t('auth.multi_factor.challenge.verify')"
        @send="send"
        @resend="(provider) => resendCode(challenge.resendUrl, provider)"
    />
    <AuthLinkButton v-if="isLoggedIn" @click="logOut(panel.path)">{{ t('layout.user_menu.logout') }}</AuthLinkButton>
    <AuthLink v-else :href="loginUrl">{{ t('auth.multi_factor.challenge.back') }}</AuthLink>
</template>
