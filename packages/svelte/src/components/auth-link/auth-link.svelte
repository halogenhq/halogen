<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { cn } from '@/lib/cn';
    import type { LinkProps } from '@/lib/link-props';
    import { SECONDARY } from './classes';

    let { class: className, ...props }: LinkProps = $props();
</script>

<Link class={cn(SECONDARY, className)} {...props} />
