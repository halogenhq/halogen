<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const Toaster = lazyPart(() => import('@/components/toaster.vue'));
</script>

<script setup lang="ts">
import { hasToasts, subscribeToToasts } from '@halogenhq/core';
import PartSuspense from '@/components/suspense.vue';
import { useSnapshot } from '@/lib/use-snapshot';

// The `Toaster` mounts with the first toast (`requestToaster`).
const shown = useSnapshot({ subscribe: subscribeToToasts, getSnapshot: hasToasts }, (has) => has);
</script>

<template>
    <PartSuspense v-if="shown"><Toaster /></PartSuspense>
</template>
