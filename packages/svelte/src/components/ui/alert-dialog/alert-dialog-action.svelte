<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof Button> = $props();
</script>

<Button data-slot="alert-dialog-action" class={cn(className)} {...props} />
