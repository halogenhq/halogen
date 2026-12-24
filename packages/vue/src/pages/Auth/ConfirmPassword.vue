<script setup lang="ts">
import { translator, type AuthConfirmPasswordProps, type SharedProps } from '@halogenhq/core';
import { Form, router } from '@inertiajs/vue3';
import { computed } from 'vue';
import { AuthLink } from '@/components/auth-link';
import { challengeDescription } from '@/components/multi-factor/challenge-code';
import ChallengeLinks from '@/components/multi-factor/challenge-links.vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import OtherMethods from '@/components/multi-factor/other-methods.vue';
import PasskeyCode from '@/components/multi-factor/passkey-code.vue';
import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.vue';
import { useRecoveryCode } from '@/components/multi-factor/use-recovery-code';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';
import { usePanel } from '@/lib/panel-context';
import { useFocusOnMount } from '@/lib/use-focus-on-mount';
import type { PageLayout } from '@/types';

type Props = AuthConfirmPasswordProps;

// A logged-in user confirms it's them before an action that requires it. The server then returns to the page that the
// action ran from, as "Cancel" does. A user with neither a password nor a second factor logs in again instead.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const t = translator(props);
        const description =
            props.provider != null
                ? challengeDescription(props.provider)
                : props.hasPassword
                  ? undefined
                  : 'auth.password_confirmation.no_password';
        return [
            AuthLayout,
            { title: t('auth.password_confirmation.title'), description: description && t(description) },
        ];
    },
});
const {
    url,
    providers,
    provider: current,
    hasPassword,
    hasRecovery,
    resendUrl,
    passkeyOptions,
    cancelUrl,
} = defineProps<Props>();
const panel = usePanel();
const t = useTranslator();
const recovery = useRecoveryCode();
const provider = computed(() => providers.find((candidate) => candidate.id === current) ?? providers[0]);
const others = computed(() => providers.filter((candidate) => candidate.id !== provider.value?.id));
useFocusOnMount(() => 'confirm-password');
</script>

<template>
    <Button v-if="!provider && !hasPassword" class="w-full" @click="logOut(panel.path)">
        {{ t('auth.password_confirmation.log_in_again') }}
    </Button>
    <PasskeyCode
        v-else-if="!recovery && provider?.input.type === 'passkey'"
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
            <RecoveryCodeField v-if="recovery" :error="errors.recovery_code" :disabled="processing" />
            <template v-else-if="provider?.input.type === 'code'">
                <input type="hidden" name="provider" :value="provider.id" />
                <CodeField :length="provider.input.length" :error="errors.code" :disabled="processing" />
            </template>
            <Field v-else :data-invalid="!!errors.password">
                <FieldLabel for="confirm-password">{{ t('auth.password_confirmation.fields.password') }}</FieldLabel>
                <Input
                    id="confirm-password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    autofocus
                    required
                    :disabled="processing"
                    :aria-invalid="!!errors.password"
                />
                <FieldError>{{ errors.password }}</FieldError>
            </Field>
            <SubmitButton :pending="processing" class="w-full">
                {{ t('auth.password_confirmation.action') }}
            </SubmitButton>
        </FieldGroup>
    </Form>
    <ChallengeLinks v-model:recovery="recovery" :resend-url="resendUrl" :has-recovery="hasRecovery" />
    <OtherMethods :url="url" :providers="others" @choose="recovery = false" />
    <AuthLink :href="cancelUrl">{{ t('actions.cancel') }}</AuthLink>
</template>
