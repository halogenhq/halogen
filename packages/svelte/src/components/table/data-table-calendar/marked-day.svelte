<script lang="ts">
    import { colorClass, type Color } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import DayNumber from './day-number.svelte';

    // The most dots that a day of a narrow month has the room for.
    const DOTS = 3;

    // A day of a month that has no room for its records' titles, with a dot for each.
    let { number, isToday, count, color }: { number: string; isToday: boolean; count: number; color: Color } = $props();
</script>

<DayNumber {isToday}>{number}</DayNumber>
<span class="flex h-2 items-center gap-1">
    {#each Math.min(count, DOTS) as dot (dot)}
        <span class={cn('size-2 rounded-full', colorClass(color, 'mark'))} data-dot=""></span>
    {/each}
</span>
