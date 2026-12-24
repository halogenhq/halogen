<script lang="ts">
    import PanelLeftIcon from '@lucide/svelte/icons/panel-left';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import { useSidebar } from './context';

    let { class: className, onclick, ...props }: ComponentProps<typeof Button> = $props();

    const sidebar = useSidebar();
</script>

<Button
    data-sidebar="trigger"
    data-slot="sidebar-trigger"
    variant="ghost"
    size="icon-sm"
    class={cn(className)}
    onclick={(event, details) => {
        onclick?.(event, details);
        sidebar.toggleSidebar();
    }}
    {...props}
>
    <PanelLeftIcon class="rtl:rotate-180" />
    <span class="sr-only">Toggle Sidebar</span>
</Button>
