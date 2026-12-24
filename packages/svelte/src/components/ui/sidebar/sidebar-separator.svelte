<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Separator } from '@/components/ui/separator';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof Separator> = $props();
</script>

<Separator
    data-slot="sidebar-separator"
    data-sidebar="separator"
    class={cn('mx-2 w-auto bg-sidebar-border', className)}
    {...props}
/>
