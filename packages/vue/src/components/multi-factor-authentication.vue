<script lang="ts">
// Under the panel's path.
const BASE = 'multi-factor-authentication';
</script>

<script setup lang="ts">
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { needsFactor } from '@halogenhq/core/multi-factor-authentication';
import { computed } from 'vue';
import { sectionId } from '@/components/fields/section.vue';
import AppAuthentication from '@/components/multi-factor/app-authentication.vue';
import EmailAuthentication from '@/components/multi-factor/email-authentication.vue';
import HostedProvider from '@/components/multi-factor/hosted-provider.vue';
import Passkeys from '@/components/multi-factor/passkeys.vue';
import { Section, type SectionVariant } from '@/components/patterns/section';
import RecoveryCodesDialog from '@/components/recovery-codes-dialog.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// Every change leads a user who hasn't confirmed it's them recently to the confirm page first, which returns here. A code
// only proves that an app or a mailbox works, as it's turned on. The set-up page draws it `flat`, inside its own card, whose
// heading says the same as the section's.
const { state, variant } = defineProps<{
    state: MultiFactorAuthenticationState;
    variant?: SectionVariant;
    // Beside its heading, as the profile's sections are.
    aside?: boolean;
}>();
const panel = usePanel();
const t = useTranslator();
const base = computed(() => `${panel.value.path}/${BASE}`);
const title = computed(() => t('auth.multi_factor.title'));
const description = computed(() =>
    t(needsFactor(state) ? 'auth.multi_factor.required_description' : 'auth.multi_factor.description'),
);
</script>

<template>
    <Section
        :id="sectionId(title)"
        :variant="variant"
        :aside="aside"
        :title="variant === 'flat' ? undefined : title"
        :description="variant === 'flat' ? undefined : description"
    >
        <div class="-mx-(--card-spacing) flex flex-col divide-y">
            <AppAuthentication v-if="state.app" :base="base" :app="state.app" :confirm-url="state.confirmUrl" />
            <EmailAuthentication v-if="state.email" :base="base" :email="state.email" />
            <Passkeys v-if="state.passkeys" :base="base" :passkeys="state.passkeys" :confirm-url="state.confirmUrl" />
            <HostedProvider
                v-for="provider in state.providers ?? []"
                :key="provider.id"
                :base="base"
                :provider="provider"
            />
        </div>
        <RecoveryCodesDialog />
    </Section>
</template>
