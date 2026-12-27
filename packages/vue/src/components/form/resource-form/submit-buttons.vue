<script lang="ts">
// The submit button that creates the record and returns to a blank create form.
export const ANOTHER = 'another';
</script>

<script setup lang="ts">
import type { SaveButton } from '@halogenhq/core';
import { useTemplateRef, type ComponentPublicInstance } from 'vue';
import SaveButtons from '@/components/form/save-buttons.vue';
import type { ButtonSize } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

defineProps<{
    // A wizard may name the save button itself.
    label?: string;
    size: ButtonSize;
    edits: boolean;
    createsAnother: boolean;
    saveButtons: SaveButton[];
    // What sent the save, while it runs.
    sent: 'save' | 'another' | SaveButton | null;
    processing: boolean;
    busy: boolean;
}>();
const emit = defineEmits<{ press: [button: SaveButton, element: HTMLElement] }>();
const t = useTranslator();
const save = useTemplateRef<ComponentPublicInstance>('save');
defineExpose({ element: () => elementOf(save.value) });
</script>

<template>
    <SubmitButton
        ref="save"
        :size="size"
        :pending="sent === 'save'"
        :disabled="busy"
        :focusable-when-disabled="processing"
    >
        {{ label ?? t(edits ? 'resources.form.save' : 'resources.form.create') }}
    </SubmitButton>
    <SubmitButton
        v-if="createsAnother"
        :name="ANOTHER"
        :size="size"
        variant="outline"
        :pending="sent === 'another'"
        :disabled="busy"
    >
        {{ t('resources.form.create_another') }}
    </SubmitButton>
    <SaveButtons
        :buttons="saveButtons"
        :size="size"
        :sent="typeof sent === 'object' ? sent?.name : undefined"
        :disabled="busy"
        @press="(button, element) => emit('press', button, element)"
    />
</template>
