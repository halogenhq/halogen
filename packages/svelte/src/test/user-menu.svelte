<script lang="ts">
    import { NavUser } from '@/components/shell/nav-user';
    import { SidebarProvider } from '@/components/ui/sidebar';

    let { placement }: { placement: 'sidebar' | 'topbar' } = $props();
</script>

<SidebarProvider><NavUser {placement} /></SidebarProvider>
