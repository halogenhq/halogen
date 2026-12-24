<script setup lang="ts">
import { AppSidebar } from '@/components/shell/app-sidebar';
import { useShellSidebar } from '@/lib/use-shell-sidebar';

// With the navigation in the topbar, the sidebar opens over the page below its breakpoint alone.
const { overPage } = useShellSidebar();
</script>

<template>
    <AppSidebar v-if="overPage" />
</template>
