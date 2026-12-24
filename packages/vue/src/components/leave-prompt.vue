<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const DiscardDialog = lazyPart(() => import('@/components/actions/discard-dialog.vue'));
</script>

<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { getLeaving, keepEditing, leave, subscribeToLeaving } from '@/lib/leaving';
import { useSnapshot } from '@/lib/use-snapshot';

// Asks before a visit leaves a changed form (`useUnsavedChanges`). It sits beside the page, whose layout may be a
// host's own.
const leaving = useSnapshot({ subscribe: subscribeToLeaving, getSnapshot: getLeaving }, (visit) => visit);

let stop: (() => void) | undefined;
onMounted(() => (stop = router.on('navigate', keepEditing)));
onBeforeUnmount(() => stop?.());
</script>

<template>
    <PartSuspense v-if="leaving">
        <DiscardDialog :open="leaving.open" @keep="keepEditing" @discard="leave" />
    </PartSuspense>
</template>
