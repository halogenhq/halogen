<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const IdleDialog = lazyPart(() => import('@/components/idle-dialog.vue'));
</script>

<script setup lang="ts">
import PartSuspense from '@/components/suspense.vue';
import { usePanel } from '@/lib/panel-context';
import { useIsHydrated } from '@/lib/use-hydrated';

// Beside the page, whose layout may be a host's own. The server ends the login without it too.
const panel = usePanel();
const isHydrated = useIsHydrated();
</script>

<template>
    <PartSuspense v-if="isHydrated && (panel?.reportsActivity || panel?.loginSecondsLeft)">
        <template #failed />
        <IdleDialog />
    </PartSuspense>
</template>
