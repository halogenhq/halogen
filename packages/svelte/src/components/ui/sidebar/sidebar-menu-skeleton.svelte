<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';

    let { class: className, showIcon = false, ...props }: SvelteHTMLElements['div'] & { showIcon?: boolean } = $props();

    // Random width between 50 to 90%.
    const width = `${Math.floor(Math.random() * 40) + 50}%`;
</script>

<div
    data-slot="sidebar-menu-skeleton"
    data-sidebar="menu-skeleton"
    class={cn('flex h-8 items-center gap-2 rounded-md px-2', className)}
    {...props}
>
    {#if showIcon}<Skeleton class="size-4 rounded-md" data-sidebar="menu-skeleton-icon" />{/if}
    <Skeleton
        class="h-4 max-w-(--skeleton-width) flex-1"
        data-sidebar="menu-skeleton-text"
        style="--skeleton-width: {width}"
    />
</div>
