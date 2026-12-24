<script lang="ts">
    import { ComboboxEmpty as ComboboxEmptyPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxEmptyPrimitive> = $props();
</script>

<ComboboxEmptyPrimitive
    class={cn(
        'hidden w-full justify-center py-2 text-center text-sm text-muted-foreground group-data-empty/combobox-content:flex',
        className,
    )}
    {...props}
/>
