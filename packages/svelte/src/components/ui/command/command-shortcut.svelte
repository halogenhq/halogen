<script lang="ts">
    import { CommandShortcut as CommandShortcutPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof CommandShortcutPrimitive> = $props();
</script>

<CommandShortcutPrimitive
    class={cn(
        'ms-auto text-xs tracking-widest text-muted-foreground group-data-highlighted/command-item:text-foreground group-data-selected/command-item:text-foreground',
        className,
    )}
    {...props}
/>
