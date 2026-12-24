<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import type { LinkTarget } from './context';

    let { link, children, ...props }: { link: LinkTarget; children?: Snippet; [name: string]: unknown } = $props();
</script>

{#if link.isPage}
    <Link {...props} href={link.attributes.href!}>{@render children?.()}</Link>
{:else}
    <a {...props} {...link.attributes}>{@render children?.()}</a>
{/if}
