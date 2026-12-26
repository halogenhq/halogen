<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import {
    acceptConfirmation,
    chooseConfirmation,
    confirmationDescription,
    dismissConfirmation,
    refuseConfirmation,
    resendConfirmationCode,
} from '@halogenhq/core/password-confirmation';
import { useHttp } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { AuthLinkButton } from '@/components/auth-link';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge-answer';
import PasswordConfirmationForm from '@/components/password-confirmation-form.vue';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Each time the dialog opens it starts over.
const { confirmation, panelPath, loading } = defineProps<{
    confirmation: PasswordConfirmation;
    panelPath: string;
    loading: boolean;
}>();
const t = useTranslator();
const recovery = ref(false);
const form = useHttp<ChallengeAnswer>({});
const description = computed(() =>
    recovery.value ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(confirmation),
);

function send(answer: ChallengeAnswer, onError: () => void) {
    form.transform(() => answer)
        .post(confirmation.url, {
            onSuccess: acceptConfirmation,
            onError: () => {
                onError();
                if (answer.provider && confirmation.passkeyOptions) void chooseConfirmation(answer.provider, toast);
            },
        })
        .catch((failure: unknown) => refuseConfirmation(failure, toast));
}
function choose(provider: string) {
    form.clearErrors();
    void chooseConfirmation(provider, toast);
}
</script>

<template>
    <DialogHeader class="pe-8">
        <DialogTitle>{{ t('auth.password_confirmation.title') }}</DialogTitle>
        <DialogDescription v-if="description">{{ t(description) }}</DialogDescription>
    </DialogHeader>
    <PasswordConfirmationForm
        v-model:recovery="recovery"
        :confirmation="confirmation"
        :panel-path="panelPath"
        :errors="form.errors"
        :processing="form.processing || loading"
        in-place
        @send="send"
        @resend="resendConfirmationCode(toast)"
        @choose="choose"
    />
    <AuthLinkButton @click="dismissConfirmation">{{ t('actions.cancel') }}</AuthLinkButton>
</template>
