<script lang="ts">
import type { Action, RecordView } from '@halogenhq/core';
import { chunks } from '@/components/actions/action-chunks';
import { lazyPart } from '@/lib/lazy';

const RecordViewModal = lazyPart(chunks.view);

export interface ViewModalProps {
    // The URL of the record's resource, under which the record's `record-view` answers what the modal shows.
    resourceUrl: string;
    recordKey: string;
    // The record's title as its row shows it, which the heading names while the record loads.
    record?: string;
    // Whose words, width and slide-over the modal takes. A row that previews its record has none.
    action?: Action;
    open: boolean;
    // Where the focus returns when the modal closes, or `null` for UI SDK's own return.
    finalFocus: () => HTMLElement | null;
}
</script>

<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, watchPostEffect } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { useJson } from '@/lib/http';

// The record's View page in a modal, for a `ViewAction` that opens in one or a row that previews its record: the
// record's `record-view` endpoint answers its infolist with every lazy section's entries, or its form read-only,
// under the policy's `view`. The read starts as the modal opens, beside the modal's code rather than after it. When it
// doesn't answer, the user goes to the page instead.
const { resourceUrl, recordKey, record, action, open, finalFocus } = defineProps<ViewModalProps>();
const emit = defineEmits<{
    'update:open': [open: boolean];
    // Once the modal has closed and its animation has ended.
    closed: [];
}>();
const url = computed(() => `${resourceUrl}/${encodeURIComponent(recordKey)}`);
const { data: view, error } = useJson<RecordView>(() => `${url.value}/record-view`);

watchPostEffect(() => {
    if (error.value !== undefined) router.visit(url.value);
});
</script>

<template>
    <PartSuspense>
        <RecordViewModal
            :view="view"
            :record="record"
            :action="action"
            :open="open"
            :final-focus="finalFocus"
            @update:open="(next: boolean) => emit('update:open', next)"
            @closed="emit('closed')"
        />
    </PartSuspense>
</template>
