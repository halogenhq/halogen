<script lang="ts">
    import { createPlannerGrid, type PlannerGrid, type PlannerGridOptions } from '@halogenhq/core/planner';
    import type { RowState } from '@halogenhq/core/table';
    import { onMount, untrack } from 'svelte';
    import { drawPlanner } from './draw-planner';

    // The grid draws in the browser alone, so the names of the rows hold its place until it has.
    let { options }: { options: PlannerGridOptions<RowState> } = $props();

    let target: HTMLElement | null = null;
    let isDrawn = $state(false);
    let grid: PlannerGrid<RowState> | undefined;

    onMount(() => {
        const created = createPlannerGrid(target!, drawPlanner, options);
        grid = created;
        isDrawn = true;
        return () => created.destroy();
    });
    $effect(() => {
        const next = options;
        // The grid's own state is Svelte's too, and no reason to run this again.
        untrack(() => grid?.setOptions(next));
    });
</script>

<div bind:this={target}></div>
{#if !isDrawn}
    <ul class="divide-y pt-9">
        {#each options.lanes as { key, label } (key)}
            <li class="flex h-14 items-center px-4 text-sm font-medium"><bdi class="min-w-0 truncate">{label}</bdi></li>
        {/each}
    </ul>
{/if}
