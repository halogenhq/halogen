<script lang="ts">
    import { PopoverDescription as PopoverDescriptionPrimitive } from '@ui-sdk/svelte/popover';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof PopoverDescriptionPrimitive> = $props();
</script>

<PopoverDescriptionPrimitive class={cn('text-muted-foreground', className)} {...props} />
