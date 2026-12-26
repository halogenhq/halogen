<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import { computed } from 'vue';
import Challenge from '@/components/multi-factor/challenge.vue';
import type { ChallengeAnswer, ChallengeButton } from '@/components/multi-factor/challenge-answer';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';

// The confirm page's and the dialog's. A user with neither a password nor a second factor logs in again instead.
const { confirmation, panelPath, errors, processing } = defineProps<{
    confirmation: PasswordConfirmation;
    panelPath: string;
    errors: ChallengeAnswer;
    processing: boolean;
}>();
const slots = defineSlots<{ footer?: (props: { button?: ChallengeButton }) => unknown }>();
const recovery = defineModel<boolean>('recovery', { required: true });
const emit = defineEmits<{
    send: [answer: ChallengeAnswer, onError: () => void];
    resend: [provider: string];
    choose: [provider: string];
}>();
const t = useTranslator();
const hasFactor = computed(() => confirmation.providers.length > 0);
const logIn = computed(() => ({
    label: t('auth.password_confirmation.log_in_again'),
    props: { type: 'button' as const, onClick: () => logOut(panelPath) },
}));
</script>

<template>
    <template v-if="!hasFactor && !confirmation.hasPassword">
        <slot name="footer" :button="logIn">
            <Button v-bind="logIn.props" class="w-full">{{ logIn.label }}</Button>
        </slot>
    </template>
    <Challenge
        v-else
        v-model:recovery="recovery"
        :challenge="confirmation"
        :errors="errors"
        :processing="processing"
        :submit="t('auth.password_confirmation.action')"
        :with-password="!hasFactor"
        @send="(answer, onError) => emit('send', answer, onError)"
        @resend="(provider) => emit('resend', provider)"
        @choose="(provider) => emit('choose', provider)"
    >
        <template v-if="slots.footer" #footer="{ button }"><slot name="footer" :button="button" /></template>
    </Challenge>
</template>
