<script setup lang="ts">
import { RenderHook } from '@/components/render-hook';
import { usePanel } from '@/lib/panel-context';
import TenantPopover from './tenant-popover.vue';

// A search field can't sit in a menu, whose items take the focus from it, so this is a popover.
const { placement } = defineProps<{ placement: 'sidebar' | 'topbar' }>();
const panel = usePanel();
</script>

<template>
    <template v-if="panel.tenant?.menu">
        <RenderHook hook="tenantMenuBefore" />
        <TenantPopover :tenant="panel.tenant" :menu="panel.tenant.menu" :placement="placement" />
        <RenderHook hook="tenantMenuAfter" />
    </template>
</template>
