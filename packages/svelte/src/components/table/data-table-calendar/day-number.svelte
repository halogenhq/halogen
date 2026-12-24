<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    let { isToday, children }: { isToday: boolean; children: Snippet } = $props();
</script>

<span
    class={cn(
        'inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1 text-sm tabular-nums',
        isToday && 'bg-primary font-medium text-primary-foreground',
    )}
>
    {@render children()}
</span>
