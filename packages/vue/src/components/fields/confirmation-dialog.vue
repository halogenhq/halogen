<script setup lang="ts">
import { colorClass, type FormAction } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { computed, useId } from 'vue';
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

// Drawn as a record action's confirmation: the focus starts on Cancel of a danger action, so that Enter never runs what
// the user hasn't read yet.
const { action } = defineProps<{ action: FormAction }>();
const emit = defineEmits<{ confirm: [] }>();
const open = defineModel<boolean>('open', { required: true });
const t = useTranslator();
const id = useId();
const label = computed(() => actionLabel(action, t));

const initialFocus = () => document.getElementById(`${id}-${action.color === 'danger' ? 'cancel' : 'submit'}`);
</script>

<template>
    <AlertDialog v-model:open="open" :container="body">
        <AlertDialogContent
            :initial-focus="initialFocus"
            v-bind="action.modalDescription ? {} : { 'aria-describedby': `${id}-heading` }"
        >
            <AlertDialogHeader>
                <AlertDialogTitle :id="`${id}-heading`">{{ action.modalHeading ?? label }}</AlertDialogTitle>
                <AlertDialogDescription v-if="action.modalDescription">
                    {{ action.modalDescription }}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel :id="`${id}-cancel`">{{ t('actions.cancel') }}</AlertDialogCancel>
                <AlertDialogAction
                    :id="`${id}-submit`"
                    :class="action.color ? colorClass(action.color, 'solid') : undefined"
                    @click="emit('confirm')"
                >
                    {{ action.modalSubmitActionLabel ?? label }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
