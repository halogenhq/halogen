<script lang="ts">
    import { ComboboxGroupLabel as ComboboxGroupLabelPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxGroupLabelPrimitive> = $props();
</script>

<ComboboxGroupLabelPrimitive class={cn('px-2 py-1.5 text-xs text-muted-foreground', className)} {...props} />
