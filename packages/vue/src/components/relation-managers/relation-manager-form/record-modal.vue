<script setup lang="ts">
import { recordKey, type Action, type RecordModal, type Resource } from '@halogenhq/core';
import { RECORD_MODAL, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/vue3';
import { usePanel } from '@/lib/panel-context';
import RelationManagerForm from './relation-manager-form.vue';

// The modal under the simple resource's own URL, which the list's URL opens (`recordModalUrl`). It closes on the
// client, dropping the modal from the list's URL and its prop.
const { resource, modal, action, only } = defineProps<{
    resource: Resource;
    // The list's `recordModal` prop.
    modal: RecordModal;
    action?: Action;
    only: string[];
}>();

const page = usePage();
const panel = usePanel();
const close = () =>
    router.replace({
        url: recordModalUrl(page.url),
        preserveState: true,
        preserveScroll: true,
        props: (current) => ({ ...current, [RECORD_MODAL]: null }),
    });
</script>

<template>
    <RelationManagerForm
        :key="modal.record ? recordKey(resource, modal.record) : ''"
        :resource="resource"
        :manager-url="`${panel.path}/${resource.slug}`"
        :record="modal.record ?? undefined"
        :option-labels="modal.optionLabels"
        :file-urls="modal.fileUrls"
        :download-urls="modal.downloadUrls"
        :file-details="modal.fileDetails"
        :locked-form="modal.lockedForm ?? undefined"
        :only="only"
        :action="action"
        @closed="close"
    />
</template>
