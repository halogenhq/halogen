<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Input } from '@/components/ui/input';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof Input>;

    let { class: className, value = $bindable(), render, ...props }: Props = $props();
</script>

{#snippet control({ props }: Parameters<NonNullable<Props['render']>>[0])}
    <!-- The group's focus and invalid styles find its control by this slot. -->
    <input {...props} data-slot="input-group-control" />
{/snippet}

<Input
    render={render ?? control}
    class={cn(
        'flex-1 rounded-none border-0 bg-transparent shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent disabled:opacity-100 aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent',
        className,
    )}
    bind:value
    {...props}
/>
