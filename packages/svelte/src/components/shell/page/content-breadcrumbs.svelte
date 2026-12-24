<script lang="ts">
    import type { BreadcrumbItem, SubNavigationItem } from '@halogenhq/core';
    import { EnvironmentBadge } from '@/components/environment-indicator';
    import { SidebarToggle } from '@/components/shell/app-sidebar';
    import { PageBreadcrumbs } from '@/components/shell/app-sidebar-header';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';

    let { title, breadcrumbs, tabs }: { title: string; breadcrumbs: BreadcrumbItem[]; tabs?: SubNavigationItem[] } =
        $props();
    const panel = usePanel();
    const shell = useShellSidebar();
</script>

<!-- A space inside would keep `empty:` from matching. -->
<div class="flex min-h-8 min-w-0 items-center gap-2 empty:hidden">
    {#if panel.current.withoutTopbar && shell.hasToggle}<SidebarToggle />{/if}<PageBreadcrumbs
        {title}
        {breadcrumbs}
        {tabs}
    />{#if panel.current.withoutTopbar}<EnvironmentBadge class="ms-auto" />{/if}
</div>
