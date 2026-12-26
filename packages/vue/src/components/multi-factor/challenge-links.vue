<script setup lang="ts">
import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
import { useTranslator } from '@/lib/i18n';

// Another code, and a recovery code in place of the factor's.
const { isCodeSent, hasRecovery } = defineProps<{ isCodeSent: boolean; hasRecovery: boolean }>();
const recovery = defineModel<boolean>('recovery', { required: true });
const emit = defineEmits<{ resend: [] }>();
const t = useTranslator();
</script>

<template>
    <div v-if="(!recovery && isCodeSent) || hasRecovery" :class="AUTH_LINKS">
        <AuthLinkButton v-if="!recovery && isCodeSent" @click="emit('resend')">
            {{ t('auth.multi_factor.challenge.resend') }}
        </AuthLinkButton>
        <AuthLinkButton v-if="hasRecovery" @click="recovery = !recovery">
            {{ t(recovery ? 'auth.multi_factor.challenge.use_code' : 'auth.multi_factor.challenge.use_recovery_code') }}
        </AuthLinkButton>
    </div>
</template>
