<script lang="ts">
    import { ComboboxSeparator as ComboboxSeparatorPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxSeparatorPrimitive> = $props();
</script>

<ComboboxSeparatorPrimitive class={cn('-mx-1 my-1 h-px bg-border', className)} {...props} />
