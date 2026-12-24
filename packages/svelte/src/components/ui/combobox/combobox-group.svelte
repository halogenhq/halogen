<script lang="ts">
    import { ComboboxGroup as ComboboxGroupPrimitive } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ComboboxGroupPrimitive> = $props();
</script>

<ComboboxGroupPrimitive class={cn(className)} {...props} />
