<script lang="ts">
    import { Button } from '@ui-sdk/svelte/button';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import { SECONDARY } from './classes';

    let { class: className, ...props }: ComponentProps<typeof Button> = $props();
</script>

<Button type="button" class={cn(SECONDARY, className)} {...props} />
