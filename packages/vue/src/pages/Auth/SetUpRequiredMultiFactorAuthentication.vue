<script setup lang="ts">
import { translator, type AuthSetUpRequiredMultiFactorAuthenticationProps, type SharedProps } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import { AuthLinkButton } from '@/components/auth-link';
import MultiFactorAuthentication from '@/components/multi-factor-authentication.vue';
import { Button } from '@/components/patterns/button';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { logOut } from '@/lib/log-out';
import { usePanel } from '@/lib/panel-context';
import type { PageLayout } from '@/types';

// A user whom the panel requires a second factor of sees this until they turn one on.
defineOptions({
    layout: (props: SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            {
                title: t('auth.multi_factor.set_up.title'),
                description: t('auth.multi_factor.set_up.description'),
            },
        ];
    },
});
const { multiFactorAuthentication, continueUrl } = defineProps<AuthSetUpRequiredMultiFactorAuthenticationProps>();
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <MultiFactorAuthentication :state="multiFactorAuthentication" variant="flat" />
    <Button v-if="continueUrl" class="w-full">
        <template #render="{ props, children }">
            <Link :href="continueUrl" v-bind="props"><component :is="children" /></Link>
        </template>
        {{ t('auth.multi_factor.set_up.continue') }}
    </Button>
    <AuthLinkButton v-else @click="logOut(panel.path)">{{ t('layout.user_menu.logout') }}</AuthLinkButton>
</template>
