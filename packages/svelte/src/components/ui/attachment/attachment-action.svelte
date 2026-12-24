<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let { class: className, variant, size = 'icon-xs', ...props }: ComponentProps<typeof Button> = $props();
</script>

<Button data-slot="attachment-action" variant={variant ?? 'ghost'} {size} class={cn(className)} {...props} />
