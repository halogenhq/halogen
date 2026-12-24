<script lang="ts">
    import type { TextPrime } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import { textColor } from './text-color';

    let { component }: { component: TextPrime } = $props();
</script>

<p class={cn('text-sm', textColor(component.color))}>{component.content}</p>
