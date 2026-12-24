<script setup lang="ts">
import { modalWidth, type RichEditorBlockForm } from '@halogenhq/core';
import { blockForm } from '@halogenhq/core/rich-content';
import type { BlockEdit } from '@halogenhq/core/rich-editor';
import { ref, shallowRef, watch } from 'vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import BlockForm from './block-form.vue';

// The server validates the values with the form's rules, and answers the config and the preview, or the errors of the
// form's fields.
const { url, edit } = defineProps<{
    // They serve the block's form and preview.
    url: string;
    resourceUrl: string;
    edit: BlockEdit;
}>();
const emit = defineEmits<{
    // The config as the server validated it.
    saved: [config: Record<string, unknown>];
    // Once the modal's closing animation has ended.
    closed: [];
}>();
const t = useTranslator();
const open = ref(true);
const form = shallowRef<RichEditorBlockForm | null>(null);
const failed = ref(false);

watch(
    [() => url, () => edit.block.id],
    ([address, id], _, onCleanup) => {
        const controller = new AbortController();
        onCleanup(() => controller.abort());
        blockForm(address, id, controller.signal).then(
            (loaded) => (form.value = loaded),
            () => controller.signal.aborted || (failed.value = true),
        );
    },
    { immediate: true },
);

function saved(config: Record<string, unknown>) {
    emit('saved', config);
    open.value = false;
}
</script>

<template>
    <!-- A dialog renders in place, so the page's form would hold this one's form: the body holds it instead. -->
    <ResponsiveDialog
        v-model:open="open"
        :container="body"
        @open-change-complete="(next: boolean) => next || emit('closed')"
    >
        <ResponsiveDialogContent :class="cn('@container', modalWidth(null, 'lg'))">
            <DialogHeader class="pe-8">
                <DialogTitle>{{ form?.heading ?? edit.block.label }}</DialogTitle>
            </DialogHeader>
            <BlockForm
                v-if="form"
                :form="form"
                :url="url"
                :resource-url="resourceUrl"
                :edit="edit"
                @saved="saved"
                @cancel="open = false"
            />
            <p v-else-if="failed" role="alert" class="text-sm text-destructive">
                {{ t('forms.fields.editor.block_failed') }}
            </p>
            <Skeleton v-else class="h-24 w-full" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
