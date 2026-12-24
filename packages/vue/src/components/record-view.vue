<script setup lang="ts">
import type { RecordView as View } from '@halogenhq/core';
import FileProps from '@/components/files/file-props.vue';
import { FORM_FILES, RECORD_FILES } from '@/components/files/file-refresh';
import ReadOnlyForm from '@/components/record/read-only-form.vue';
import RecordInfolist from '@/components/record/record-infolist.vue';

// Without an infolist, the form shows read-only, each field's value as an entry would, and nothing submits.
const { fillsPage = true, ...view } = defineProps<
    View & {
        // The record's page holds every entry in a card, and a modal holds them itself.
        fillsPage?: boolean;
    }
>();
defineSlots<{ after?: () => unknown }>();
</script>

<template>
    <FileProps :value="fillsPage ? (view.resource.infolist ? RECORD_FILES : FORM_FILES) : null">
        <RecordInfolist
            v-if="view.resource.infolist"
            v-bind="view"
            :infolist="view.resource.infolist"
            :fills-page="fillsPage"
        >
            <template v-if="$slots.after" #after><slot name="after" /></template>
        </RecordInfolist>
        <template v-else>
            <ReadOnlyForm v-bind="view" :fills-page="fillsPage" />
            <slot name="after" />
        </template>
    </FileProps>
</template>
