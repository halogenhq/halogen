<script lang="ts">
    import { Avatar as AvatarPrimitive } from '@ui-sdk/svelte/avatar';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        size = 'default',
        ...props
    }: ComponentProps<typeof AvatarPrimitive> & {
        size?: 'default' | 'sm' | 'lg';
    } = $props();
</script>

<AvatarPrimitive
    data-size={size}
    class={cn(
        'group/avatar relative flex size-8 shrink-0 rounded-full select-none after:absolute after:inset-0 after:rounded-full after:border after:border-border after:mix-blend-darken data-[size=lg]:size-10 data-[size=sm]:size-6 dark:after:mix-blend-lighten',
        className,
    )}
    {...props}
/>
