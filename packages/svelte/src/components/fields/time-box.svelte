<script lang="ts">
    import { timeRuns } from '@halogenhq/core/date-time';
    import { TimeInput, TimeInputSegment } from '@ui-sdk/svelte/time-input';
    import type { ComponentProps } from 'svelte';
    import { InputGroup } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';

    // UI SDK's segmented time in the registry's input group, which draws the focus and the invalid ring of the controls
    // in it. A segment is a 24 px target that holds two digits, and the day period, such as PM or CH, as wide as its
    // text.
    let {
        value = $bindable(),
        invalid,
        class: className,
        ...props
    }: Omit<ComponentProps<typeof TimeInput>, 'class' | 'render' | 'children' | 'value'> & {
        value?: string | null;
        invalid?: boolean;
        class?: string;
    } = $props();
</script>

<TimeInput
    bind:value
    aria-invalid={invalid}
    class={cn('w-fit min-w-28 shrink-0 px-2 text-sm tabular-nums pointer-coarse:text-base', className)}
    {...props}
>
    {#snippet render({ props, children, state })}
        <InputGroup {...props}>{@render children?.(state)}</InputGroup>
    {/snippet}
    {#snippet children(state)}
        {#each timeRuns(state.segments) as run (run.key)}
            <span dir={run.dir} class="flex items-center">
                {#each run.segments as segment (segment.key)}
                    {#if segment.editable}
                        <TimeInputSegment
                            {segment}
                            aria-invalid={invalid}
                            class="min-h-6 min-w-6 rounded-sm bg-transparent text-center outline-none field-sizing-content focus:bg-accent focus:text-accent-foreground data-empty:text-muted-foreground"
                        >
                            <!-- The slot whose focus and invalid state the group reads, in place of the segment's own. -->
                            {#snippet render({ props })}<input {...props} data-slot="input-group-control" />{/snippet}
                        </TimeInputSegment>
                    {:else}
                        <TimeInputSegment {segment} />
                    {/if}
                {/each}
            </span>
        {/each}
    {/snippet}
</TimeInput>
