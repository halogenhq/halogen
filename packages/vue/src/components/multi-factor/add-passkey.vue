<script setup lang="ts">
import { isBlankText } from '@halogenhq/core';
import { createPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import { useSetUp, VISIT } from '@/components/multi-factor/visit';
import SubmitButton from '@/components/submit-button.vue';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

// Registers the credential that the browser's ceremony answers. An answer ends its ceremony, so a refused one starts
// another.
const { base, confirmUrl } = defineProps<{ base: string; confirmUrl: string }>();
const emit = defineEmits<{ done: [] }>();
const t = useTranslator();
const name = ref('');
const pending = ref(false);
const errors = ref<Record<string, string>>({});
const supported = isPasskeySupported();
const {
    data: options,
    failed,
    reload,
} = useSetUp<Parameters<typeof createPasskey>[0]>(
    () => (supported ? `${base}/passkeys/create` : null),
    () => confirmUrl,
);

async function add() {
    if (!options.value) return;
    errors.value = {};
    pending.value = true;
    const credential = await createPasskey(options.value).catch(() => null);
    if (!credential) {
        errors.value = { credential: t('auth.multi_factor.passkey.failed') };
        pending.value = false;
        return;
    }
    router.post(
        `${base}/passkeys`,
        { name: name.value, credential },
        {
            ...VISIT,
            onSuccess: () => emit('done'),
            onError: (invalid) => {
                errors.value = invalid;
                reload();
            },
            onFinish: () => (pending.value = false),
        },
    );
}
</script>

<template>
    <DialogHeader>
        <DialogTitle>{{ t('auth.multi_factor.passkey.add') }}</DialogTitle>
        <DialogDescription>
            {{ t(supported ? 'auth.multi_factor.passkey.description' : 'auth.multi_factor.passkey.unsupported') }}
        </DialogDescription>
    </DialogHeader>
    <form v-if="supported" novalidate @submit.prevent="add">
        <FieldGroup>
            <Field :data-invalid="!!(errors.name ?? errors.credential)">
                <FieldLabel for="mfa-passkey-name">{{ t('auth.multi_factor.passkey.name') }}</FieldLabel>
                <Input
                    id="mfa-passkey-name"
                    v-model="name"
                    name="name"
                    :maxlength="255"
                    required
                    :aria-invalid="!!errors.name"
                />
                <FieldError>{{ errors.name ?? errors.credential }}</FieldError>
            </Field>
            <p v-if="failed" role="alert" class="text-sm text-destructive">
                {{ t('auth.multi_factor.passkey.load_failed') }}
            </p>
            <SubmitButton :pending="pending" :disabled="!options || isBlankText(name)" class="w-full">
                {{ t('auth.multi_factor.passkey.add') }}
            </SubmitButton>
        </FieldGroup>
    </form>
</template>
