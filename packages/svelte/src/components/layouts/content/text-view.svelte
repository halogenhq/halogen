<script lang="ts">
    import { textColor, type TextPrime } from '@halogenhq/core';
    import { cn } from '@/lib/cn';

    let { component }: { component: TextPrime } = $props();
</script>

<p class={cn('text-sm', textColor(component.color))}>{component.content}</p>
