<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import { computed, ref } from 'vue';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge-answer';
import ChallengeLinks from '@/components/multi-factor/challenge-links.vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import OtherMethods from '@/components/multi-factor/other-methods.vue';
import PasskeyCode from '@/components/multi-factor/passkey-code.vue';
import PasswordField from '@/components/multi-factor/password-field.vue';
import RecoveryCodeField from '@/components/multi-factor/recovery-code-field.vue';
import SubmitButton from '@/components/submit-button.vue';
import { FieldGroup } from '@/components/ui/field';

// What the user answers to prove who they are: at the login, on the confirm page and in the dialog over an action.
const { challenge, errors, processing, submit, withPassword, inPlace } = defineProps<{
    challenge: Pick<
        PasswordConfirmation,
        'url' | 'providers' | 'provider' | 'resendUrl' | 'passkeyOptions' | 'hasRecovery'
    >;
    errors: ChallengeAnswer;
    processing: boolean;
    submit: string;
    // Whether a user without a second factor answers with their password.
    withPassword?: boolean;
    // Whether another of the user's factors shows where the challenge is, in place of a visit to its page.
    inPlace?: boolean;
}>();
// Whether the answer is a recovery code, in place of the factor's.
const recovery = defineModel<boolean>('recovery', { required: true });
const emit = defineEmits<{
    send: [answer: ChallengeAnswer, onError: () => void];
    resend: [provider: string];
    choose: [provider: string];
}>();
// A wrong answer empties the field, which takes the focus again.
const attempt = ref(0);
const provider = computed(
    () => challenge.providers.find((candidate) => candidate.id === challenge.provider) ?? challenge.providers[0],
);
const others = computed(() => challenge.providers.filter((candidate) => candidate.id !== provider.value?.id));
const fieldKey = computed(() => `${provider.value?.id}-${attempt.value}`);

const send = (answer: ChallengeAnswer) => emit('send', answer, () => void attempt.value++);

function sendForm(event: Event) {
    if (!processing) send(Object.fromEntries(new FormData(event.currentTarget as HTMLFormElement)) as ChallengeAnswer);
}
function choose(id: string) {
    recovery.value = false;
    emit('choose', id);
}
</script>

<template>
    <PasskeyCode
        v-if="!recovery && provider?.input.type === 'passkey'"
        :options="challenge.passkeyOptions"
        :error="errors.code"
        :processing="processing"
        @answer="(code) => send({ provider: provider?.id, code })"
    />
    <form v-else novalidate @submit.prevent="sendForm">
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
            <SubmitButton :pending="processing" class="w-full">{{ submit }}</SubmitButton>
        </FieldGroup>
    </form>
    <ChallengeLinks
        v-model:recovery="recovery"
        :is-code-sent="!!challenge.resendUrl"
        :has-recovery="challenge.hasRecovery"
        @resend="provider && emit('resend', provider.id)"
    />
    <OtherMethods :url="challenge.url" :providers="others" :in-place="inPlace" @choose="choose" />
</template>
