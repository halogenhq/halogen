<script lang="ts">
    import { ProgressTrack as ProgressTrackPrimitive } from '@ui-sdk/svelte/progress';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ProgressTrackPrimitive> = $props();
</script>

<ProgressTrackPrimitive
    class={cn('relative flex h-1 w-full items-center overflow-x-hidden rounded-full bg-muted', className)}
    data-slot="progress-track"
    {...props}
/>
