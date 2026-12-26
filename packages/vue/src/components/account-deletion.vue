<script setup lang="ts">
import type { AccountDeletionState } from '@halogenhq/core';
import { confirmFirst } from '@halogenhq/core/password-confirmation';
import { router } from '@inertiajs/vue3';
import { InfoIcon } from '@lucide/vue';
import { ref } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import { sectionId } from '@/components/fields/section.vue';
import { Button } from '@/components/patterns/button';
import { Section } from '@/components/patterns/section';
import { useTranslator } from '@/lib/i18n';
import { useResumed } from '@/lib/use-resumed';

// The confirm page returns to the profile with `delete_account`, which opens the dialog again. A denied user sees the reason in place of the button.
const { state } = defineProps<{ state: AccountDeletionState }>();
const t = useTranslator();
const confirming = ref(false);
useResumed(
    'delete_account',
    () => !state.denial,
    () => (confirming.value = true),
);
const destroy = () =>
    confirmFirst({ requiresPasswordConfirmation: true }, () => router.delete(state.url, { preserveScroll: true }));
</script>

<template>
    <Section :id="sectionId(t('auth.account_deletion.title'))" aside :title="t('auth.account_deletion.title')">
        <p v-if="state.denial" role="note" class="flex items-start gap-2 text-muted-foreground">
            <InfoIcon aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
            {{ state.denial }}
        </p>
        <div v-else class="flex gap-2">
            <Button variant="destructive" @click="confirming = true">{{ t('auth.account_deletion.action') }}</Button>
        </div>
        <ConfirmDialog
            v-model:open="confirming"
            :title="t('auth.account_deletion.confirm.title')"
            :description="t('auth.account_deletion.confirm.description')"
            :submit="t('auth.account_deletion.action')"
            danger
            @confirm="destroy"
        />
    </Section>
</template>
