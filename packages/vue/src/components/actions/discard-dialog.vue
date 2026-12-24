<script setup lang="ts">
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { useTranslator } from '@/lib/i18n';

// Asks before a modal closes, or a visit leaves the page, with the changes of a form.
const { open } = defineProps<{ open: boolean }>();
const emit = defineEmits<{ keep: []; discard: [] }>();
const t = useTranslator();
</script>

<template>
    <AlertDialog :open="open" @update:open="(next: boolean) => !next && emit('keep')">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>{{ t('actions.modal.unsaved.heading') }}</AlertDialogTitle>
                <AlertDialogDescription>{{ t('actions.modal.unsaved.description') }}</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('actions.modal.unsaved.keep') }}</AlertDialogCancel>
                <AlertDialogAction variant="destructive" @click="() => emit('discard')">
                    {{ t('actions.modal.unsaved.discard') }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
