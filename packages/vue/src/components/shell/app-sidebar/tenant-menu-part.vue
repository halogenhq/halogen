<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const TenantMenu = lazyPart(() => import('@/components/shell/tenant-menu/tenant-menu.vue'));
</script>

<script setup lang="ts">
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';

// Only a panel with tenants draws the tenant menu. Its placeholder is as high as the menu's trigger, so that what
// follows it doesn't move as it arrives (UX-062).
const { placement } = defineProps<{ placement: 'sidebar' | 'topbar' }>();
</script>

<template>
    <PartSuspense>
        <TenantMenu :placement="placement" />
        <template #fallback>
            <Skeleton
                :class="
                    placement === 'sidebar' ? 'h-12 w-full group-data-[collapsible=icon]:size-8' : 'h-10 w-40 shrink-0'
                "
            />
        </template>
    </PartSuspense>
</template>
