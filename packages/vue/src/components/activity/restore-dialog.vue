<script setup lang="ts">
import { ifMatch, restoreWrite, type ActivityEntry, type ActivityRestorePreview } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { ChangeValue } from '@/components/activity-timeline';
import MergeDialog from '@/components/form/merge-dialog.vue';
import { useTranslator } from '@/lib/i18n';

// The restore's preview in the stale-save merge's dialog, with the earlier values chosen. A save since the preview
// restores nothing, and its toast says so.
const { entry, preview } = defineProps<{
    entry: ActivityEntry;
    // What the restore would write on the record as it stands, which holds a change at least.
    preview: ActivityRestorePreview;
}>();
const emit = defineEmits<{ close: [] }>();

const t = useTranslator();
const errors = ref<Record<string, string>>({});
const processing = ref(false);
const fields = computed(() =>
    preview.changes.map((change) => ({
        name: change.field,
        label: change.label,
        // The slot draws both sides.
        current: '',
        other: '',
        error: errors.value[change.field],
    })),
);
const changeOf = (name: string) => preview.changes.find((change) => change.field === name)!;

function restore(chosen: string[]) {
    const body = restoreWrite(chosen);
    if (!body || !entry.restoreUrl) return emit('close');
    router.post(
        entry.restoreUrl,
        { ...body },
        {
            headers: ifMatch(preview.version),
            preserveScroll: true,
            preserveState: true,
            onStart: () => void (processing.value = true),
            onError: (refused) => void (errors.value = refused),
            onSuccess: () => emit('close'),
            onFinish: () => void (processing.value = false),
        },
    );
}
</script>

<template>
    <MergeDialog
        v-if="entry.restoreUrl"
        :id="`restore-${entry.id}`"
        :heading="t('activity.restore.heading')"
        :description="t('activity.restore.description')"
        :fields="fields"
        :sides="{ current: t('activity.restore.current'), other: t('activity.restore.earlier') }"
        initial="other"
        :confirm="t('activity.restore.label')"
        :cancel="t('actions.cancel')"
        :busy="processing"
        @confirm="restore"
        @dismiss="emit('close')"
    >
        <template #value="{ field, side }">
            <ChangeValue
                :change="changeOf(field.name)"
                :value="side === 'current' ? changeOf(field.name).old : changeOf(field.name).new"
            />
        </template>
    </MergeDialog>
</template>
