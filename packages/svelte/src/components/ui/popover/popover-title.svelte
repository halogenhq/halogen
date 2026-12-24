<script lang="ts">
    import { PopoverTitle as PopoverTitlePrimitive } from '@ui-sdk/svelte/popover';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof PopoverTitlePrimitive> = $props();
</script>

<PopoverTitlePrimitive class={cn('font-medium', className)} {...props} />
