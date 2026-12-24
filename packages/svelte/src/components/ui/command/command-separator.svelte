<script lang="ts">
    import { CommandSeparator as CommandSeparatorPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof CommandSeparatorPrimitive> = $props();
</script>

<CommandSeparatorPrimitive class={cn('-mx-1 h-px bg-border', className)} {...props} />
