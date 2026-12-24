<script setup lang="ts">
import type { AppAuthenticationState } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { SmartphoneIcon } from '@lucide/vue';
import { ref } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import AppSetUp from '@/components/multi-factor/app-set-up.vue';
import Factor from '@/components/multi-factor/factor.vue';
import RecoveryCodesRemaining from '@/components/multi-factor/recovery-codes-remaining.vue';
import { VISIT } from '@/components/multi-factor/visit';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { useTranslator } from '@/lib/i18n';

const { base, app, confirmUrl } = defineProps<{ base: string; app: AppAuthenticationState; confirmUrl: string }>();
const t = useTranslator();
const setsUp = ref(false);
const regenerates = ref(false);
const disables = ref(false);
const regenerate = () => router.post(`${base}/app/recovery-codes`, {}, VISIT);
const disable = () => router.delete(`${base}/app`, VISIT);
</script>

<template>
    <Factor :title="t('auth.multi_factor.app.label')" :is-enabled="app.isEnabled">
        <template #icon><SmartphoneIcon class="size-4" /></template>
        <template v-if="app.isEnabled && app.isRecoverable" #details>
            <RecoveryCodesRemaining
                :count="app.recoveryCodesRemaining"
                :can-regenerate="!!app.canRegenerateRecoveryCodes"
            />
        </template>
        <template v-if="app.isEnabled">
            <Button
                v-if="app.isRecoverable && app.canRegenerateRecoveryCodes"
                variant="outline"
                @click="regenerates = true"
            >
                {{ t('auth.multi_factor.recovery_codes.regenerate') }}
            </Button>
            <Button variant="outline" @click="disables = true">{{ t('auth.multi_factor.disable') }}</Button>
        </template>
        <Button v-else variant="outline" @click="setsUp = true">{{ t('auth.multi_factor.app.set_up') }}</Button>
        <ResponsiveDialog v-model:open="setsUp">
            <ResponsiveDialogContent>
                <AppSetUp
                    v-if="setsUp"
                    :base="base"
                    :length="app.codeLength"
                    :confirm-url="confirmUrl"
                    @done="setsUp = false"
                />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
        <ConfirmDialog
            v-model:open="regenerates"
            :title="t('auth.multi_factor.recovery_codes.regenerate')"
            :description="t('auth.multi_factor.recovery_codes.regenerate_description')"
            :submit="t('auth.multi_factor.recovery_codes.regenerate')"
            @confirm="regenerate"
        />
        <ConfirmDialog
            v-model:open="disables"
            :title="t('auth.multi_factor.app.disable_heading')"
            :description="t('auth.multi_factor.app.disable_description')"
            :submit="t('auth.multi_factor.disable')"
            danger
            @confirm="disable"
        />
    </Factor>
</template>
