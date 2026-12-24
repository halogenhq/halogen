<script setup lang="ts">
import { loadEditorExtensions } from '@halogenhq/core/rich-editor';
import type { ControlEmits } from '@/components/fields/props';
import EditorField from './editor-field.vue';
import type { RichEditorProps } from './props';

// The extensions that the host registers load first, under the field's `PartSuspense`.
const props = defineProps<RichEditorProps>();
const emit = defineEmits<ControlEmits>();
const names = props.component.extensions;
const registered = names?.length ? await loadEditorExtensions(names) : [];
</script>

<template>
    <EditorField
        v-bind="props"
        :registered="registered"
        @change="(value) => emit('change', value)"
        @blur="emit('blur')"
    />
</template>
