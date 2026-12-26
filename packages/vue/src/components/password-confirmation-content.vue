<script setup lang="ts">
import { confirmationDescription, type AskedConfirmation } from '@halogenhq/core/password-confirmation';
import { useHttp } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge-answer';
import PasswordConfirmationForm from '@/components/password-confirmation-form.vue';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Each question starts over.
const { question } = defineProps<{ question: AskedConfirmation }>();
const t = useTranslator();
const recovery = ref(false);
const form = useHttp<ChallengeAnswer>({});
const description = computed(() =>
    recovery.value ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(question.confirmation),
);

function send(answer: ChallengeAnswer, onError: () => void) {
    const { confirmation, accept, refuse, choose } = question;
    form.transform(() => answer)
        .post(confirmation.url, {
            onSuccess: (_, { status }) => accept(status, toast),
            onError: () => {
                onError();
                if (answer.provider && confirmation.passkeyOptions) void choose(answer.provider, toast);
            },
        })
        .catch((failure: unknown) => refuse(failure, toast));
}
function chooseOther(provider: string) {
    form.clearErrors();
    void question.choose(provider, toast);
}
</script>

<template>
    <DialogHeader class="pe-8">
        <DialogTitle>{{ t('auth.password_confirmation.title') }}</DialogTitle>
        <DialogDescription v-if="description">{{ t(description) }}</DialogDescription>
    </DialogHeader>
    <PasswordConfirmationForm
        v-model:recovery="recovery"
        :confirmation="question.confirmation"
        :panel-path="question.panelPath"
        :errors="form.errors"
        :processing="form.processing || question.loading"
        @send="send"
        @resend="question.resend(toast)"
        @choose="chooseOther"
    >
        <template #footer="{ button }">
            <DialogFooter>
                <Button type="button" variant="outline" @click="question.dismiss()">{{ t('actions.cancel') }}</Button>
                <SubmitButton v-if="button" v-bind="button.props">{{ button.label }}</SubmitButton>
            </DialogFooter>
        </template>
    </PasswordConfirmationForm>
</template>
