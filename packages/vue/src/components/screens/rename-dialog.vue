<script setup lang="ts">
import { isBlankText } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { ref, useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import { toastErrors } from '@/lib/writes';

const { title: current, url } = defineProps<{ title: string; url: string }>();
const emit = defineEmits<{ close: [] }>();

const TITLE_LIMIT = 120;

const t = useTranslator();
const id = useId();
const open = ref(true);
const title = ref(current);
const processing = ref(false);

function submit() {
    if (isBlankText(title.value) || processing.value) return;
    router.patch(
        url,
        { title: title.value },
        {
            preserveScroll: true,
            preserveState: true,
            onStart: () => void (processing.value = true),
            onSuccess: () => void (open.value = false),
            onError: toastErrors,
            onFinish: () => void (processing.value = false),
        },
    );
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
        <ResponsiveDialogContent class="sm:max-w-md!">
            <form class="contents" @submit.prevent="submit">
                <DialogHeader>
                    <DialogTitle>{{ t('screens.rename') }}</DialogTitle>
                </DialogHeader>
                <Field>
                    <FieldLabel :for="`${id}-title`">{{ t('screens.title_label') }}</FieldLabel>
                    <Input
                        :id="`${id}-title`"
                        v-model:value="title"
                        :maxlength="TITLE_LIMIT"
                        required
                        autocomplete="off"
                    />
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
