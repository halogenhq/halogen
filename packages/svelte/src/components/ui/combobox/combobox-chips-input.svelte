<script lang="ts">
    import { ComboboxInput as ComboboxInputPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxInputPrimitive> = $props();
</script>

<ComboboxInputPrimitive class={cn('min-w-16 flex-1 outline-none', className)} {...props} />
