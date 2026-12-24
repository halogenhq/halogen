<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import { SECONDARY } from './classes';

    let { class: className, ...props }: ComponentProps<typeof Link> = $props();
</script>

<Link class={cn(SECONDARY, className)} {...props} />
