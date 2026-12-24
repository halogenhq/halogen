<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { SidebarProvider, SidebarTrigger } from '@/components/ui/sidebar';
    import Read from '@/test/sidebar-read.svelte';

    let props: Omit<ComponentProps<typeof SidebarProvider>, 'children'> = $props();
</script>

<SidebarProvider {...props}><SidebarTrigger /><Read /></SidebarProvider>
