<script lang="ts">
    import { SelectSeparator as SelectSeparatorPrimitive } from '@ui-sdk/svelte/select';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof SelectSeparatorPrimitive> = $props();
</script>

<SelectSeparatorPrimitive class={cn('pointer-events-none -mx-1 my-1 h-px bg-border', className)} {...props} />
