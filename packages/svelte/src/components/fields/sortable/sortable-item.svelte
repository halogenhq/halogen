<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import { parts } from './parts';

    // The `render` snippet draws the item as another element, such as a table's row.
    let { class: className, ...props }: ComponentProps<typeof parts.Item> & { class?: string } = $props();
</script>

<parts.Item
    class={cn(
        'data-dragging:relative data-dragging:z-10 data-dragging:translate-x-(--drag-x) data-dragging:translate-y-(--drag-y) data-dragging:shadow-lg data-moving:outline-2 data-moving:outline-offset-2 data-moving:outline-ring',
        className,
    )}
    {...props}
/>
