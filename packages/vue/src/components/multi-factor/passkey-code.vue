<script setup lang="ts">
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// Sends the passkey's answer as the challenge's code.
const { url, provider, options } = defineProps<{ url: string; provider: string; options?: unknown }>();
const t = useTranslator();
const pending = ref(false);
const error = ref<string>();
const supported = computed(() => isPasskeySupported() && !!options);

async function confirm() {
    error.value = undefined;
    pending.value = true;
    const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
    if (!code) {
        error.value = t('auth.multi_factor.passkey.failed');
        pending.value = false;
        return;
    }
    router.post(
        url,
        { provider, code },
        {
            onSuccess: () => router.flushAll(),
            onError: (errors) => (error.value = errors.code),
            onFinish: () => (pending.value = false),
        },
    );
}
</script>

<template>
    <FieldGroup>
        <SubmitButton v-if="supported" :pending="pending" class="w-full" @click="confirm">
            {{ t('auth.multi_factor.challenge.use_passkey') }}
        </SubmitButton>
        <FieldDescription v-else class="text-center">{{ t('auth.multi_factor.passkey.unsupported') }}</FieldDescription>
        <FieldError>{{ error }}</FieldError>
    </FieldGroup>
</template>
