<script setup lang="ts">
import type { AppAuthenticationSecret } from '@halogenhq/core';
import { Form } from '@inertiajs/vue3';
import { CopyIcon } from '@lucide/vue';
import CodeField from '@/components/multi-factor/code-field.vue';
import QrCode from '@/components/multi-factor/qr-code.vue';
import { useSetUp, VISIT } from '@/components/multi-factor/visit';
import { Button } from '@/components/patterns/button';
import Spinner from '@/components/patterns/spinner.vue';
import SubmitButton from '@/components/submit-button.vue';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

// The new secret never enters the page's props.
const { base, length, confirmUrl } = defineProps<{ base: string; length: number; confirmUrl: string }>();
const emit = defineEmits<{ done: [] }>();
const t = useTranslator();
const { data: secret, failed } = useSetUp<AppAuthenticationSecret>(
    () => `${base}/app/create`,
    () => confirmUrl,
);
</script>

<template>
    <DialogHeader>
        <DialogTitle>{{ t('auth.multi_factor.app.label') }}</DialogTitle>
        <DialogDescription>{{ t('auth.multi_factor.app.set_up_description') }}</DialogDescription>
    </DialogHeader>
    <p v-if="failed" role="alert" class="text-sm text-destructive">{{ t('auth.multi_factor.app.load_failed') }}</p>
    <div v-else-if="!secret" class="flex justify-center py-6" aria-busy="true">
        <Spinner class="text-muted-foreground" />
    </div>
    <div v-else class="flex flex-col items-center gap-4">
        <QrCode :text="secret.url" :label="t('auth.multi_factor.app.qr_code')" />
        <Field>
            <FieldLabel for="mfa-app-secret">{{ t('auth.multi_factor.app.secret') }}</FieldLabel>
            <div class="flex gap-2">
                <Input id="mfa-app-secret" :value="secret.secret" readonly class="font-mono" />
                <Button
                    variant="outline"
                    size="icon"
                    :aria-label="t('auth.multi_factor.recovery_codes.copy')"
                    @click="copyText(secret.secret, t)"
                >
                    <CopyIcon aria-hidden="true" />
                </Button>
            </div>
        </Field>
        <Form
            v-slot="{ errors, processing }"
            :action="`${base}/app`"
            method="post"
            :options="VISIT"
            reset-on-error
            class="w-full"
            @success="emit('done')"
        >
            <FieldGroup>
                <CodeField :length="length" :error="errors.code" :disabled="processing" />
                <SubmitButton :pending="processing" class="w-full">{{ t('auth.multi_factor.enable') }}</SubmitButton>
            </FieldGroup>
        </Form>
    </div>
</template>
