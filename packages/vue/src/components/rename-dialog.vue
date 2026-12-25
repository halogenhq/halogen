<script setup lang="ts">
import { isBlankText } from '@halogenhq/core';
import { ref, useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

const {
    title: current,
    limit,
    rename,
    finalFocus,
} = defineProps<{
    title: string;
    // In characters.
    limit: number;
    // Whether the dialog closes, as it does once the new title is saved.
    rename: (title: string) => Promise<boolean>;
    // What takes the focus as the dialog closes, where a menu that closed opened it.
    finalFocus?: () => HTMLElement | null | undefined;
}>();
const emit = defineEmits<{ close: [] }>();

const t = useTranslator();
const id = useId();
const open = ref(true);
const title = ref(current);
const processing = ref(false);

async function submit() {
    if (isBlankText(title.value) || processing.value) return;
    processing.value = true;
    const renamed = await rename(title.value);
    processing.value = false;
    if (renamed) open.value = false;
}
function change(next: boolean) {
    if (!processing.value) open.value = next;
}
</script>

<template>
    <ResponsiveDialog
        :open="open"
        @update:open="change"
        @open-change-complete="(next: boolean) => next || emit('close')"
    >
        <ResponsiveDialogContent class="sm:max-w-md!" :final-focus="finalFocus">
            <form class="contents" @submit.prevent="submit">
                <DialogHeader>
                    <DialogTitle>{{ t('screens.rename') }}</DialogTitle>
                </DialogHeader>
                <Field>
                    <FieldLabel :for="`${id}-title`">{{ t('screens.title_label') }}</FieldLabel>
                    <Input :id="`${id}-title`" v-model:value="title" :maxlength="limit" required autocomplete="off" />
                </Field>
                <DialogFooter>
                    <Button type="button" variant="outline" :disabled="processing" @click="open = false">
                        {{ t('actions.cancel') }}
                    </Button>
                    <SubmitButton :pending="processing" :disabled="isBlankText(title)">
                        {{ t('screens.rename') }}
                    </SubmitButton>
                </DialogFooter>
            </form>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
