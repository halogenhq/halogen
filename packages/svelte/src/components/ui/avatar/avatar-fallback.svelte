<script lang="ts">
    import { AvatarFallback as AvatarFallbackPrimitive } from '@ui-sdk/svelte/avatar';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof AvatarFallbackPrimitive> = $props();
</script>

<AvatarFallbackPrimitive
    class={cn(
        'flex size-full items-center justify-center rounded-full bg-muted text-sm text-muted-foreground group-data-[size=sm]/avatar:text-xs',
        className,
    )}
    {...props}
/>
