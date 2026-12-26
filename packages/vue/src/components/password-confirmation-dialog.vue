<script setup lang="ts">
import type { PasswordConfirmation } from '@halogenhq/core';
import { dismissConfirmation } from '@halogenhq/core/password-confirmation';
import PasswordConfirmationContent from '@/components/password-confirmation-content.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';

// Over the page whose action asks for it, with what the confirm page offers.
const { open, confirmation, panelPath, loading } = defineProps<{
    open: boolean;
    confirmation: PasswordConfirmation;
    panelPath: string;
    loading: boolean;
}>();
</script>

<template>
    <ResponsiveDialog :open="open" @update:open="(next: boolean) => next || dismissConfirmation()">
        <ResponsiveDialogContent class="gap-5 sm:max-w-sm! [&_[data-slot=field-separator-content]]:bg-popover">
            <PasswordConfirmationContent :confirmation="confirmation" :panel-path="panelPath" :loading="loading" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
