<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { CommandItem } from '@/components/ui/command';
    import { cn } from '@/lib/cn';

    // The registry keeps the room of its check on every row, which would hold the details off the row's end.
    let { class: className, ...props }: ComponentProps<typeof CommandItem> = $props();
</script>

<CommandItem
    class={cn(
        'min-h-9 gap-3 px-3 pointer-coarse:min-h-11 [&>svg:first-child]:text-muted-foreground not-data-[checked=true]:[&>svg:last-child]:hidden',
        className,
    )}
    {...props}
/>
