<script setup lang="ts">
import { translator, type AuthMultiFactorChallengeProps, type SharedProps } from '@halogenhq/core';
import { Form, router } from '@inertiajs/vue3';
import { computed } from 'vue';
import { AuthLink, AuthLinkButton } from '@/components/auth-link';
import { challengeDescription } from '@/components/multi-factor/challenge-code';
import ChallengeLinks from '@/components/multi-factor/challenge-links.vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import OtherMethods from '@/components/multi-factor/other-methods.vue';
import PasskeyCode from '@/components/multi-factor/passkey-code.vue';
import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.vue';
import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code';
import SubmitButton from '@/components/submit-button.vue';
import { FieldGroup } from '@/components/ui/field';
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
const {
    providers,
    provider: current,
    url,
    resendUrl,
    passkeyOptions,
    hasRecovery,
    isLoggedIn,
    loginUrl,
} = defineProps<Props>();
const panel = usePanel();
const t = useTranslator();
const recovery = useRecoveryCode();
const provider = computed(() => providers.find((candidate) => candidate.id === current) ?? providers[0]);
const others = computed(() => providers.filter((candidate) => candidate.id !== provider.value?.id));
</script>

<template>
    <PasskeyCode
        v-if="!recovery && provider?.input.type === 'passkey'"
        :url="url"
        :provider="provider.id"
        :options="passkeyOptions"
    />
    <Form
        v-else
        v-slot="{ errors, processing }"
        :action="url"
        method="post"
        reset-on-error
        v-bind="{ novalidate: true }"
        @success="router.flushAll()"
    >
        <FieldGroup>
            <input type="hidden" name="provider" :value="provider?.id ?? ''" />
            <CodeField
                v-if="!recovery && provider?.input.type === 'code'"
                :length="provider.input.length"
                :error="errors.code"
                :disabled="processing"
            />
            <RecoveryCodeField v-else :error="errors.recovery_code" :disabled="processing" />
            <SubmitButton :pending="processing" class="w-full">
                {{ t('auth.multi_factor.challenge.verify') }}
            </SubmitButton>
        </FieldGroup>
    </Form>
    <ChallengeLinks v-model:recovery="recovery" :resend-url="resendUrl" :has-recovery="hasRecovery" />
    <OtherMethods :url="url" :providers="others" @choose="recovery = false" />
    <AuthLinkButton v-if="isLoggedIn" @click="logOut(panel.path)">{{ t('layout.user_menu.logout') }}</AuthLinkButton>
    <AuthLink v-else :href="loginUrl">{{ t('auth.multi_factor.challenge.back') }}</AuthLink>
</template>
