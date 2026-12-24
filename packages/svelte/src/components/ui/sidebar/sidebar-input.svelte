<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Input } from '@/components/ui/input';
    import { cn } from '@/lib/cn';

    let { class: className, value = $bindable(), ...props }: ComponentProps<typeof Input> = $props();
</script>

<Input
    data-slot="sidebar-input"
    data-sidebar="input"
    class={cn('h-8 w-full bg-background shadow-none', className)}
    bind:value
    {...props}
/>
