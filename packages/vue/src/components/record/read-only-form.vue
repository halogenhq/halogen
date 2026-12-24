<script setup lang="ts">
import { recordKey, type RecordView } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import FormRenderer from '@/components/form/form-renderer.vue';
import { usePanel } from '@/lib/panel-context';
import { useFormStore } from '@/lib/use-form-store';

const { resource, record, optionLabels, fileUrls, downloadUrls, fileDetails, entryUrls, fillsPage } = defineProps<
    Omit<RecordView, 'lazyEntries'> & { fillsPage: boolean }
>();
defineOptions({ inheritAttrs: false });
const panel = usePanel();
const page = usePage();
const store = useFormStore(() => ({
    components: resource.form.components,
    operation: 'view',
    record,
    locales: resource.form.locales,
    address: page.url,
}));
</script>

<template>
    <FormRenderer
        :store="store"
        :resource-url="`${panel.path}/${resource.slug}`"
        :option-labels="optionLabels"
        :entry-urls="entryUrls"
        :columns="resource.form.columns"
        :files="{
            target: { resource: resource.slug, record: recordKey(resource, record) },
            urls: fileUrls,
            downloadUrls,
            details: fileDetails,
        }"
        :table-of-contents="!!resource.form.tableOfContents"
        :fills-page="fillsPage"
    />
</template>
