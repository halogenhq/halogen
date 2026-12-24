<script setup lang="ts">
import { RenderHook, useRenderHook } from '@/components/render-hook';
import { DropdownMenuGroup, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';

const { hook } = defineProps<{ hook: 'userMenuItemsBefore' | 'userMenuItemsAfter' }>();
const items = useRenderHook(hook);
</script>

<template>
    <template v-if="items.length > 0">
        <DropdownMenuGroup><RenderHook :hook="hook" /></DropdownMenuGroup>
        <DropdownMenuSeparator />
    </template>
</template>
