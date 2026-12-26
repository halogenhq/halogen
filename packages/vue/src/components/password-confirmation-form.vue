<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import { computed } from 'vue';
import Challenge from '@/components/multi-factor/challenge.vue';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge-answer';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';

// The confirm page's and the dialog's. A user with neither a password nor a second factor logs in again instead.
const { confirmation, panelPath, errors, processing, inPlace } = defineProps<{
    confirmation: PasswordConfirmation;
    panelPath: string;
    errors: ChallengeAnswer;
    processing: boolean;
    inPlace?: boolean;
}>();
const recovery = defineModel<boolean>('recovery', { required: true });
const emit = defineEmits<{
    send: [answer: ChallengeAnswer, onError: () => void];
    resend: [provider: string];
    choose: [provider: string];
}>();
const t = useTranslator();
const hasFactor = computed(() => confirmation.providers.length > 0);
</script>

<template>
    <Button v-if="!hasFactor && !confirmation.hasPassword" class="w-full" @click="logOut(panelPath)">
        {{ t('auth.password_confirmation.log_in_again') }}
    </Button>
    <Challenge
        v-else
        v-model:recovery="recovery"
        :challenge="confirmation"
        :errors="errors"
        :processing="processing"
        :submit="t('auth.password_confirmation.action')"
        :with-password="!hasFactor"
        :in-place="inPlace"
        @send="(answer, onError) => emit('send', answer, onError)"
        @resend="(provider) => emit('resend', provider)"
        @choose="(provider) => emit('choose', provider)"
    />
</template>
