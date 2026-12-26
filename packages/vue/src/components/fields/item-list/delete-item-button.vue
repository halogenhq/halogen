<script setup lang="ts">
import { Trash2Icon } from '@lucide/vue';
import { computed, ref } from 'vue';
import ItemButton from '@/components/fields/item-button.vue';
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

const { heading, confirm } = defineProps<{ heading: string; confirm: boolean }>();
const emit = defineEmits<{ delete: [] }>();
const t = useTranslator();
const label = computed(() => t('forms.fields.repeater.delete', { label: heading }));
const open = ref(false);

function onConfirm() {
    open.value = false;
    emit('delete');
}
</script>

<template>
    <ItemButton :label="label" @click="confirm ? (open = true) : emit('delete')"><Trash2Icon /></ItemButton>
    <AlertDialog v-if="confirm" v-model:open="open" :container="body">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>{{ t('forms.fields.repeater.confirm_delete', { label: heading }) }}</AlertDialogTitle>
                <AlertDialogDescription>
                    {{ t('forms.fields.repeater.confirm_delete_description') }}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>{{ t('actions.cancel') }}</AlertDialogCancel>
                <AlertDialogAction variant="destructive" @click="onConfirm">{{ label }}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
