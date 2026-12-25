<script setup lang="ts">
import { afterVisits } from '@halogenhq/core';
import { watch } from 'vue';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';

// `confirm` runs after the visits in flight, which it would otherwise cancel.
const { title, description, submit, danger, finalFocus } = defineProps<{
    title: string;
    description?: string;
    submit: string;
    danger?: boolean;
    // What takes the focus as the dialog closes, where a menu that closed opened it or the answer takes that away.
    finalFocus?: (confirmed: boolean) => HTMLElement | null | undefined;
}>();
const emit = defineEmits<{ confirm: [] }>();
const open = defineModel<boolean>('open', { required: true });
const t = useTranslator();
let confirmed = false;
watch(open, (next) => next && (confirmed = false));

function confirm() {
    confirmed = true;
    void afterVisits().then(() => emit('confirm'));
    open.value = false;
}
</script>

<template>
    <AlertDialog v-model:open="open" :container="body">
        <AlertDialogContent :final-focus="() => finalFocus?.(confirmed)">
            <AlertDialogHeader>
                <AlertDialogTitle>{{ title }}</AlertDialogTitle>
                <AlertDialogDescription v-if="description">{{ description }}</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('actions.cancel') }}</AlertDialogCancel>
                <AlertDialogAction :variant="danger ? 'destructive' : 'default'" @click="confirm">{{
                    submit
                }}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
