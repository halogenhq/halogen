<script lang="ts">
// The padding is the toolbar's rows and the box's edges.
const EDITOR_HEIGHTS: { [Name in FieldComponent['component']]?: string } = {
    RichEditor: 'min-h-(--editor-min-height) pt-11.75 pointer-coarse:pt-15.75',
    MarkdownEditor: 'min-h-(--editor-min-height) pt-11.75',
    CodeEditor: 'min-h-(--code-editor-min-height) pt-0.5',
};

// The avatar's zone is a row beside its portrait, and an empty one of any other layout has its icon above its words.
function fileFieldHeight({ avatar }: FileUpload, value: FieldValue) {
    const isEmpty = Array.isArray(value) ? value.length === 0 : !value;
    if (avatar) return 'h-18';
    return isEmpty ? 'h-38' : 'h-27';
}
</script>

<script setup lang="ts">
import type { FieldComponent, FileUpload } from '@halogenhq/core';
import { computed } from 'vue';
import type { FieldValue } from '@/components/fields/props';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ControlPlaceholder from './control-placeholder.vue';
import LabelledPlaceholder from './labelled-placeholder.vue';
import TextPlaceholder from './text-placeholder.vue';

// A control's within its field's frame. An editor's is as tall as the editor starts, with its toolbar and its text, which
// a locked rich editor shows alone. A file field's is as its zone, with the row of a file that it holds, and as a
// control's while it is locked.
const { component, value, disabled } = defineProps<{
    component: FieldComponent;
    value: FieldValue;
    disabled: boolean;
    labelInside: boolean;
}>();
const t = useTranslator();
const isLocked = computed(() => disabled || !!component.readOnly);
const isText = computed(() => component.component === 'RichEditor');
const isTextAlone = computed(() => isText.value && isLocked.value);
const editorHeight = computed(() => EDITOR_HEIGHTS[component.component]);
const minHeight = computed(() =>
    'minHeight' in component && !isTextAlone.value ? (component.minHeight ?? undefined) : undefined,
);
</script>

<template>
    <LabelledPlaceholder v-if="labelInside" :label="component.label" />
    <Skeleton
        v-else-if="editorHeight"
        role="status"
        :class="cn('box-content rounded-lg', isTextAlone ? 'p-px' : editorHeight)"
        :style="{ minHeight }"
    >
        <span class="sr-only">{{ t('forms.fields.editor.loading', { label: component.label }) }}</span>
        <TextPlaceholder v-if="isText" :value="value" />
    </Skeleton>
    <Skeleton
        v-else-if="component.component === 'FileUpload' && !isLocked"
        aria-hidden="true"
        :class="cn('rounded-lg', fileFieldHeight(component, value))"
    />
    <ControlPlaceholder v-else />
</template>
