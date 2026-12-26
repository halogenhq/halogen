<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import { computed, ref, useId, watch } from 'vue';
import type { ChallengeAnswer, ChallengeButton } from '@/components/multi-factor/challenge-answer';
import ChallengeLinks from '@/components/multi-factor/challenge-links.vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import MethodLinks from '@/components/multi-factor/method-links.vue';
import OtherMethods from '@/components/multi-factor/other-methods.vue';
import PasswordField from '@/components/multi-factor/password-field.vue';
import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.vue';
import { usePasskey } from '@/components/multi-factor/use-passkey';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// What the user answers to prove who they are: at the login, on the confirm page and in the dialog over an action.
const { challenge, errors, processing, submit, withPassword } = defineProps<{
    challenge: Pick<
        PasswordConfirmation,
        'url' | 'providers' | 'provider' | 'resendUrl' | 'passkeyOptions' | 'hasRecovery'
    >;
    errors: ChallengeAnswer;
    processing: boolean;
    submit: string;
    // Whether a user without a second factor answers with their password.
    withPassword?: boolean;
}>();
// The dialog's footer, around the button that answers. It has none for a passkey that the browser can't use.
const slots = defineSlots<{ footer?: (props: { button?: ChallengeButton }) => unknown }>();
// Whether the answer is a recovery code, in place of the factor's.
const recovery = defineModel<boolean>('recovery', { required: true });
const emit = defineEmits<{
    send: [answer: ChallengeAnswer, onError: () => void];
    resend: [provider: string];
    choose: [provider: string];
}>();
const t = useTranslator();
const id = useId();
// A wrong answer empties the field, which takes the focus again.
const attempt = ref(0);
const provider = computed(
    () => challenge.providers.find((candidate) => candidate.id === challenge.provider) ?? challenge.providers[0],
);
const others = computed(() => challenge.providers.filter((candidate) => candidate.id !== provider.value?.id));
const fieldKey = computed(() => `${provider.value?.id}-${attempt.value}`);

const send = (answer: ChallengeAnswer) => emit('send', answer, () => void attempt.value++);
const passkey = usePasskey(
    () => challenge.passkeyOptions,
    (code) => send({ provider: provider.value?.id, code }),
);
const { isSupported, signing, failed } = passkey;
watch(recovery, () => (failed.value = false));
const takesPasskey = computed(() => !recovery.value && provider.value?.input.type === 'passkey');
const button = computed((): ChallengeButton | undefined => {
    if (!takesPasskey.value) return { label: submit, props: { form: id, pending: processing } };
    if (!isSupported.value) return undefined;
    const label = t('auth.multi_factor.challenge.use_passkey');
    return { label, props: { type: 'button', pending: signing.value || processing, onClick: passkey.sign } };
});

function sendForm(event: Event) {
    if (!processing) send(Object.fromEntries(new FormData(event.currentTarget as HTMLFormElement)) as ChallengeAnswer);
}
function choose(other: string) {
    recovery.value = false;
    emit('choose', other);
}
</script>

<template>
    <FieldGroup v-if="takesPasskey">
        <SubmitButton v-if="button && !slots.footer" v-bind="button.props" class="w-full">{{
            button.label
        }}</SubmitButton>
        <FieldDescription v-if="!isSupported" :class="slots.footer ? undefined : 'text-center'">
            {{ t('auth.multi_factor.passkey.unsupported') }}
        </FieldDescription>
        <FieldError>
            {{ failed ? t('auth.multi_factor.passkey.failed') : signing ? undefined : errors.code }}
        </FieldError>
    </FieldGroup>
    <form v-else :id="id" novalidate @submit.prevent="sendForm">
        <FieldGroup>
            <input v-if="provider" type="hidden" name="provider" :value="provider.id" />
            <CodeField
                v-if="!recovery && provider?.input.type === 'code'"
                :key="fieldKey"
                :length="provider.input.length"
                :error="errors.code"
                :disabled="processing"
            />
            <PasswordField
                v-else-if="withPassword && !recovery"
                :key="`password-${attempt}`"
                :error="errors.password"
                :disabled="processing"
            />
            <RecoveryCodeField
                v-else
                :key="`recovery-${attempt}`"
                :error="errors.recovery_code"
                :disabled="processing"
            />
            <SubmitButton v-if="button && !slots.footer" v-bind="button.props" class="w-full">
                {{ button.label }}
            </SubmitButton>
        </FieldGroup>
    </form>
    <ChallengeLinks
        v-model:recovery="recovery"
        :is-code-sent="!!challenge.resendUrl"
        :has-recovery="challenge.hasRecovery"
        :in-dialog="!!slots.footer"
        @resend="provider && emit('resend', provider.id)"
    />
    <MethodLinks v-if="slots.footer" :providers="others" @choose="choose" />
    <OtherMethods v-else :url="challenge.url" :providers="others" @choose="recovery = false" />
    <slot name="footer" :button="button" />
</template>
