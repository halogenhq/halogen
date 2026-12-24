<script setup lang="ts">
import type { EmailAuthenticationState } from '@halogenhq/core';
import { Form, router } from '@inertiajs/vue3';
import { MailIcon } from '@lucide/vue';
import { ref } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import Factor from '@/components/multi-factor/factor.vue';
import { VISIT } from '@/components/multi-factor/visit';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// Turning them on takes a code mailed for it, which opening the dialog asks for.
const { base, email } = defineProps<{ base: string; email: EmailAuthenticationState }>();
const t = useTranslator();
const enables = ref(false);
const disables = ref(false);
const send = () => router.post(`${base}/email/codes`, {}, VISIT);
const disable = () => router.delete(`${base}/email`, VISIT);

function enable() {
    enables.value = true;
    send();
}
</script>

<template>
    <Factor :title="t('auth.multi_factor.email.label')" :is-enabled="email.isEnabled">
        <template #icon><MailIcon class="size-4" /></template>
        <Button v-if="email.isEnabled" variant="outline" @click="disables = true">
            {{ t('auth.multi_factor.disable') }}
        </Button>
        <Button v-else variant="outline" @click="enable">{{ t('auth.multi_factor.enable') }}</Button>
        <ResponsiveDialog v-model:open="enables">
            <ResponsiveDialogContent>
                <DialogHeader>
                    <DialogTitle>{{ t('auth.multi_factor.email.label') }}</DialogTitle>
                    <DialogDescription>{{ t('auth.multi_factor.email.enter_code') }}</DialogDescription>
                </DialogHeader>
                <Form
                    v-slot="{ errors, processing }"
                    :action="`${base}/email`"
                    method="post"
                    :options="VISIT"
                    reset-on-error
                    @success="enables = false"
                >
                    <FieldGroup>
                        <CodeField :length="email.codeLength" :error="errors.code" :disabled="processing" />
                        <SubmitButton :pending="processing" class="w-full">
                            {{ t('auth.multi_factor.enable') }}
                        </SubmitButton>
                        <Button variant="link" @click="send">{{ t('auth.multi_factor.challenge.resend') }}</Button>
                    </FieldGroup>
                </Form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
        <ConfirmDialog
            v-model:open="disables"
            :title="t('auth.multi_factor.email.disable_heading')"
            :submit="t('auth.multi_factor.disable')"
            danger
            @confirm="disable"
        />
    </Factor>
</template>
