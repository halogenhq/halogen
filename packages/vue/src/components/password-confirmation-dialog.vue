<script setup lang="ts">
import type { AskedConfirmation } from '@halogenhq/core/password-confirmation';
import PasswordConfirmationContent from '@/components/password-confirmation-content.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';

// Over the page whose action asks for it, with what the confirm page offers.
const { question } = defineProps<{ question: AskedConfirmation }>();
</script>

<template>
    <ResponsiveDialog :open="question.open" @update:open="(next: boolean) => next || question.dismiss()">
        <ResponsiveDialogContent class="sm:max-w-sm!">
            <PasswordConfirmationContent :key="question.id" :question="question" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
