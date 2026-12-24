<script lang="ts">
    import { CommandEmpty as CommandEmptyPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof CommandEmptyPrimitive> = $props();
</script>

<CommandEmptyPrimitive class={cn('py-6 text-center text-sm not-data-empty:py-0', className)} {...props} />
