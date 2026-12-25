<script lang="ts">
import { chunks } from '@/components/actions/action-chunks';
import { lazyPart } from '@/lib/lazy';

const ConfirmationModal = lazyPart(chunks.confirmation);
const FormModal = lazyPart(chunks.form);
</script>

<script setup lang="ts">
import { hasForm } from '@halogenhq/core/action-run';
import { router } from '@inertiajs/vue3';
import { computed, watchPostEffect } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { useActionModal } from '@/lib/use-action-modal';
import type { ActionModalProps, ModalEmits } from './context';

// A modal that depends on its record, or that a deep link opens, reads its record from the `action-modal` endpoint,
// which the server authorizes as the run. The read starts as the modal opens, beside the modal's code rather than after
// it.
const props = defineProps<ActionModalProps>();
const emit = defineEmits<ModalEmits>();
const loaded = useActionModal(() => ({
    loads: props.action.recordModal === true || props.options.authorize === true,
    resourceUrl: props.resourceUrl,
    action: props.name,
    key: props.options.key,
    open: props.open,
    parentInput: props.parentInput,
    onFailed: () => emit('update:open', false),
    onInvalid: props.onInvalid,
}));

// A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
watchPostEffect((onCleanup) => {
    if (!props.open) return;
    onCleanup(
        router.on('location', ({ detail }) => {
            if (detail.versionChange) return;
            emit('update:open', false);
            props.options.onSuccess?.();
        }),
    );
});

const shown = computed(() => ({
    ...props,
    open: props.open && !(props.options.authorize && loaded.value.loading),
    loaded: loaded.value,
}));
</script>

<template>
    <PartSuspense>
        <component
            :is="hasForm(action) ? FormModal : ConfirmationModal"
            v-bind="shown"
            @update:open="(next: boolean) => emit('update:open', next)"
            @closed="emit('closed')"
        />
    </PartSuspense>
</template>
