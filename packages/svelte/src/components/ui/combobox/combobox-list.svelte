<script lang="ts">
    import { ComboboxList as ComboboxListPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxListPrimitive> = $props();
</script>

<ComboboxListPrimitive
    class={cn(
        'no-scrollbar max-h-[min(15.75rem,max(var(--available-height),12rem)-2.25rem)] scroll-py-1 overflow-y-auto overscroll-contain p-1 [--available-height:inherit] data-empty:p-0',
        className,
    )}
    {...props}
/>
