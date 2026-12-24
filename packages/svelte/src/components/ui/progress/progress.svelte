<script lang="ts">
    import { Progress as ProgressPrimitive } from '@ui-sdk/svelte/progress';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import ProgressIndicator from './progress-indicator.svelte';
    import ProgressTrack from './progress-track.svelte';

    let { class: className, children: content, value, ...props }: ComponentProps<typeof ProgressPrimitive> = $props();
</script>

<ProgressPrimitive {value} data-slot="progress" class={cn('flex flex-wrap gap-3', className)} {...props}>
    {#snippet children(state)}
        {@render content?.(state)}
        <ProgressTrack>
            <ProgressIndicator />
        </ProgressTrack>
    {/snippet}
</ProgressPrimitive>
