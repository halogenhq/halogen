<script lang="ts">
    import { ProgressIndicator as ProgressIndicatorPrimitive } from '@ui-sdk/svelte/progress';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ProgressIndicatorPrimitive> = $props();
</script>

<ProgressIndicatorPrimitive class={cn('h-full bg-primary transition-all', className)} {...props} />
