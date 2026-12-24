<script lang="ts">
    import type { MenuScene } from '@halogenhq/conformance/scene';
    import { NavUser } from '@/components/shell/nav-user';
    import TenantMenu from '@/components/shell/tenant-menu/tenant-menu.svelte';
    import { SidebarProvider } from '@/components/ui/sidebar';

    let { scene }: { scene: MenuScene } = $props();
</script>

<SidebarProvider>
    {#if scene.menu === 'user'}<NavUser placement="topbar" />{:else}<TenantMenu placement="topbar" />{/if}
</SidebarProvider>
