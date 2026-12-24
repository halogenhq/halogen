<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
import { useTranslator } from '@/lib/i18n';

// Another code, and a recovery code in place of the factor's.
const { resendUrl } = defineProps<{ resendUrl?: string | null; hasRecovery: boolean }>();
const recovery = defineModel<boolean>('recovery', { required: true });
const t = useTranslator();

function resend() {
    if (resendUrl) router.post(resendUrl, {}, { preserveScroll: true, preserveState: true });
}
</script>

<template>
    <div v-if="(!recovery && resendUrl) || hasRecovery" :class="AUTH_LINKS">
        <AuthLinkButton v-if="!recovery && resendUrl" @click="resend">
            {{ t('auth.multi_factor.challenge.resend') }}
        </AuthLinkButton>
        <AuthLinkButton v-if="hasRecovery" @click="recovery = !recovery">
            {{ t(recovery ? 'auth.multi_factor.challenge.use_code' : 'auth.multi_factor.challenge.use_recovery_code') }}
        </AuthLinkButton>
    </div>
</template>
