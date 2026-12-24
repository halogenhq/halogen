<script setup lang="ts">
import type { BreadcrumbItem, SubNavigationItem } from '@halogenhq/core';
import { EnvironmentBadge } from '@/components/environment-indicator';
import { SidebarToggle } from '@/components/shell/app-sidebar';
import { PageBreadcrumbs } from '@/components/shell/app-sidebar-header';
import { usePanel } from '@/lib/panel-context';
import { useShellSidebar } from '@/lib/use-shell-sidebar';

const { title, breadcrumbs, tabs } = defineProps<{
    title: string;
    breadcrumbs: BreadcrumbItem[];
    tabs?: SubNavigationItem[];
}>();
const panel = usePanel();
const { hasToggle } = useShellSidebar();
</script>

<template>
    <div class="flex min-h-8 min-w-0 items-center gap-2 empty:hidden">
        <SidebarToggle v-if="panel.withoutTopbar && hasToggle" />
        <PageBreadcrumbs :title="title" :breadcrumbs="breadcrumbs" :tabs="tabs" />
        <EnvironmentBadge v-if="panel.withoutTopbar" class="ms-auto" />
    </div>
</template>
