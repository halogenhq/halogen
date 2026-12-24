<script lang="ts">
    import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof LoaderCircleIcon> = $props();
</script>

<LoaderCircleIcon
    data-slot="spinner"
    role="status"
    aria-label="Loading"
    class={cn('size-4 animate-spin', className)}
    {...props}
/>
