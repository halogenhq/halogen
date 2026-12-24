<script lang="ts">
    import { ProgressLabel as ProgressLabelPrimitive } from '@ui-sdk/svelte/progress';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ProgressLabelPrimitive> = $props();
</script>

<ProgressLabelPrimitive class={cn('text-sm font-medium', className)} data-slot="progress-label" {...props} />
