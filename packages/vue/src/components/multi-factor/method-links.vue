<script setup lang="ts">
import { useId } from 'vue';
import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The user's other factors in the dialog, whose page has them as buttons.
const { providers } = defineProps<{ providers: { id: string; label: string }[] }>();
const emit = defineEmits<{ choose: [provider: string] }>();
const t = useTranslator();
const id = useId();
</script>

<template>
    <nav v-if="providers.length > 0" :aria-labelledby="id" :class="cn(AUTH_LINKS, 'items-start')">
        <p :id="id" class="text-sm text-muted-foreground">{{ t('auth.multi_factor.challenge.methods') }}</p>
        <AuthLinkButton
            v-for="provider in providers"
            :key="provider.id"
            class="self-start"
            @click="emit('choose', provider.id)"
        >
            {{ provider.label }}
        </AuthLinkButton>
    </nav>
</template>
