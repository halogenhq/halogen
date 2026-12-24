<script lang="ts">
    import TenantMenu from '@/components/shell/tenant-menu/tenant-menu.svelte';
    import { SidebarProvider } from '@/components/ui/sidebar';

    let { placement, rail = false }: { placement: 'sidebar' | 'topbar'; rail?: boolean } = $props();
</script>

<SidebarProvider defaultOpen={!rail}><TenantMenu {placement} /></SidebarProvider>
