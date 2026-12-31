<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const FileUploadField = lazyPart(chunks.FileUpload);
</script>

<script setup lang="ts">
import type { FieldComponent } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import type { ControlProps } from '@/components/fields/props';
import { useFormSelector } from '@/lib/use-form-store';
import type { FormContext } from './context';

const { component, path, context, ...control } = defineProps<
    ControlProps<Extract<FieldComponent, { component: 'FileUpload' }>> & {
        path: string;
        context: FormContext;
        onChange: (value: FormDataConvertible) => void;
    }
>();
const emit = defineEmits<{ blur: [] }>();
const names = useFormSelector(context.store, (form) =>
    component.fileNamesField ? form.values[component.fileNamesField] : undefined,
);
const uploads = useFormSelector(context.store, (form) => form.uploads[component.name]);
</script>

<template>
    <FileUploadField
        v-bind="control"
        :component="component"
        :target="context.files?.target"
        :path="path"
        :urls="context.files?.urls?.[path]"
        :download-urls="context.files?.downloadUrls?.[path]"
        :details="context.files?.details?.[path]"
        :names="names"
        :person="context.files?.person"
        :store="context.store"
        :uploads="uploads"
        @blur="emit('blur')"
    />
</template>
