<script setup lang="ts">
import type { RichEditorBlockForm } from '@halogenhq/core';
import { BlockInvalid, previewBlock, rememberBlockPreview } from '@halogenhq/core/rich-content';
import type { BlockEdit } from '@halogenhq/core/rich-editor';
import { ref } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { Button } from '@/components/patterns/button';
import { DIALOG_BODY } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { DialogFooter } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';

const { form, url, edit } = defineProps<{
    form: RichEditorBlockForm;
    url: string;
    resourceUrl: string;
    edit: BlockEdit;
}>();
const emit = defineEmits<{ saved: [config: Record<string, unknown>]; cancel: [] }>();
const t = useTranslator();
const store = useFormStore(() => ({
    components: form.form.components,
    operation: 'create' as const,
    record: edit.config,
}));
const failure = useFormSelector(store, (state) => state.errors['']);
const pending = ref(false);

async function save() {
    pending.value = true;
    try {
        const { config, preview } = await previewBlock(url, edit.block.id, store.getSnapshot().submitted);
        const settled = config as Record<string, unknown>;
        rememberBlockPreview(url, edit.block.id, settled, preview);
        emit('saved', settled);
    } catch (error) {
        store.setErrors(error instanceof BlockInvalid ? error.errors : { '': t('forms.fields.editor.block_failed') });
    } finally {
        pending.value = false;
    }
}
</script>

<template>
    <form class="contents" novalidate @submit.prevent="save">
        <FieldGroup :class="DIALOG_BODY">
            <FormRenderer :store="store" :resource-url="resourceUrl" />
            <p v-if="failure" role="alert" class="text-sm text-destructive">{{ failure }}</p>
        </FieldGroup>
        <DialogFooter>
            <Button type="button" variant="outline" :disabled="pending" @click="emit('cancel')">
                {{ t('actions.cancel') }}
            </Button>
            <SubmitButton :pending="pending">{{ t('forms.fields.editor.apply') }}</SubmitButton>
        </DialogFooter>
    </form>
</template>
