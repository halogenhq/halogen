<script setup lang="ts">
import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { computed, ref } from 'vue';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldError, FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// The passkey's answer is the challenge's code.
const { options, error, processing } = defineProps<{ options?: unknown; error?: string; processing: boolean }>();
const emit = defineEmits<{ answer: [code: string] }>();
const t = useTranslator();
const signing = ref(false);
const failed = ref(false);
const supported = computed(() => isPasskeySupported() && !!options);

async function sign() {
    failed.value = false;
    signing.value = true;
    const code = await getPasskey(options as Parameters<typeof getPasskey>[0]);
    signing.value = false;
    if (code) emit('answer', code);
    else failed.value = true;
}
</script>

<template>
    <FieldGroup>
        <SubmitButton v-if="supported" type="button" :pending="signing || processing" class="w-full" @click="sign">
            {{ t('auth.multi_factor.challenge.use_passkey') }}
        </SubmitButton>
        <FieldDescription v-else class="text-center">{{ t('auth.multi_factor.passkey.unsupported') }}</FieldDescription>
        <FieldError>{{ failed ? t('auth.multi_factor.passkey.failed') : signing ? undefined : error }}</FieldError>
    </FieldGroup>
</template>
