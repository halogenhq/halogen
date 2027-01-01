<script lang="ts">
    import { colorClass, type Color } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import DayNumber from './day-number.svelte';

    // A day of a month that has no room for its records' titles, with a dot for each.
    let { number, isToday, colors }: { number: string; isToday: boolean; colors: Color[] } = $props();
</script>

<DayNumber {isToday}>{number}</DayNumber>
<span class="flex h-2 items-center gap-1">
    {#each colors as color, index (index)}
        <span class={cn('size-2 rounded-full', colorClass(color, 'mark'))} data-dot=""></span>
    {/each}
</span>
