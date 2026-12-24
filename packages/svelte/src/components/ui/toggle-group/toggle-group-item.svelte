<script lang="ts">
    import { Toggle as TogglePrimitive } from '@ui-sdk/svelte/toggle';
    import type { ComponentProps } from 'svelte';
    import { toggleVariants, type ToggleVariants } from '@/components/ui/toggle';
    import { cn } from '@/lib/cn';
    import { useToggleGroup } from './context';

    let {
        class: className,
        variant = 'default',
        size = 'default',
        ...props
    }: ComponentProps<typeof TogglePrimitive> & ToggleVariants = $props();

    const group = useToggleGroup();
    const drawn = $derived({ variant: group.variant || variant, size: group.size || size });
</script>

<TogglePrimitive
    data-variant={drawn.variant}
    data-size={drawn.size}
    data-spacing={group.spacing}
    class={cn(
        'shrink-0 group-data-[spacing=0]/toggle-group:rounded-none group-data-[spacing=0]/toggle-group:px-2 focus:z-10 focus-visible:z-10 group-data-[spacing=0]/toggle-group:has-data-[icon=inline-end]:pe-1.5 group-data-[spacing=0]/toggle-group:has-data-[icon=inline-start]:ps-1.5 group-data-horizontal/toggle-group:data-[spacing=0]:first:rounded-s-lg group-data-vertical/toggle-group:data-[spacing=0]:first:rounded-t-lg group-data-horizontal/toggle-group:data-[spacing=0]:last:rounded-e-lg group-data-vertical/toggle-group:data-[spacing=0]:last:rounded-b-lg group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:border-s-0 group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:border-t-0 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-s group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-t',
        toggleVariants(drawn),
        className,
    )}
    {...props}
/>
