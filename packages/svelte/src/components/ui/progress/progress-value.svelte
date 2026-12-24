<script lang="ts">
    import { ProgressValue as ProgressValuePrimitive } from '@ui-sdk/svelte/progress';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ProgressValuePrimitive> = $props();
</script>

<ProgressValuePrimitive
    class={cn('ms-auto text-sm text-muted-foreground tabular-nums', className)}
    data-slot="progress-value"
    {...props}
/>
