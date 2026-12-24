<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const TenantMenu = lazyPart(() => import('@/components/shell/tenant-menu/tenant-menu.vue'));
</script>

<script setup lang="ts">
import PartSuspense from '@/components/suspense.vue';
import TenantMenuPlaceholder from './tenant-menu-placeholder.vue';

// Only a panel with tenants draws the tenant menu.
const { placement } = defineProps<{ placement: 'sidebar' | 'topbar' }>();
</script>

<template>
    <PartSuspense>
        <TenantMenu :placement="placement" />
        <template #fallback><TenantMenuPlaceholder :placement="placement" /></template>
    </PartSuspense>
</template>
