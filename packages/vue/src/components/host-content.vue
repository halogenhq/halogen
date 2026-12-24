<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded with the first host page in a cluster.
const SubNavigation = lazyPart(() => import('@/components/sub-navigation.vue'));
</script>

<script setup lang="ts">
import type { SubNavigationItem } from '@halogenhq/core';
import PartSuspense from '@/components/suspense.vue';

defineProps<{ items?: SubNavigationItem[] | null }>();
</script>

<template>
    <PartSuspense v-if="items?.length">
        <SubNavigation :items="items"><slot /></SubNavigation>
    </PartSuspense>
    <slot v-else />
</template>
