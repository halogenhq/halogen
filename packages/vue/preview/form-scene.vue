<script setup lang="ts">
import type { FormScene } from '@halogenhq/conformance/scene';
import { computed } from 'vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormStore } from '@/lib/use-form-store';
import OpenedScene from './opened-scene.vue';

const { scene } = defineProps<{ scene: FormScene }>();
const isNew = computed(() => scene.operation === 'create');
const store = useFormStore(() => ({
    components: scene.form.components,
    operation: scene.operation,
    record: isNew.value ? undefined : scene.record,
    errors: scene.props?.errors,
    live: scene.props?.live,
    actions: { url: '/admin/posts/form-actions', action: 'create', states: scene.props?.formActions ?? {} },
}));
const files = computed(() => ({
    target: { resource: 'posts', record: isNew.value ? undefined : '1' },
    urls: scene.props?.fileUrls,
    downloadUrls: scene.props?.downloadUrls,
    details: scene.props?.fileDetails,
}));
</script>

<template>
    <component
        :is="scene.open ? OpenedScene : 'div'"
        v-bind="scene.open ? { field: scene.open } : { class: 'contents' }"
    >
        <FormRenderer
            :store="store"
            resource-url="/admin/posts"
            :columns="scene.form.columns"
            :option-labels="scene.props?.optionLabels"
            :entry-urls="scene.props?.entryUrls"
            :record-key="isNew ? undefined : '1'"
            :files="files"
            :table-of-contents="scene.form.tableOfContents"
        />
    </component>
</template>
