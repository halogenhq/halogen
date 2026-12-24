<script lang="ts">
    import { MenuSeparator as MenuSeparatorPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof MenuSeparatorPrimitive> = $props();
</script>

<MenuSeparatorPrimitive class={cn('-mx-1 my-1 h-px bg-border', className)} {...props} />
