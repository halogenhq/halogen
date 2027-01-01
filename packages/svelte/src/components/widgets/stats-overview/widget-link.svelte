<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { useIsPanelUrl } from '@/lib/use-is-panel-url.svelte';

    // The host may name any address, and a visit can't leave the panel.
    let { href, children, ...props }: { href: string; children?: Snippet; [prop: string]: unknown } = $props();
    const isPanelUrl = useIsPanelUrl();
</script>

{#if isPanelUrl(href)}
    <Link {...props} {href}>{@render children?.()}</Link>
{:else}
    <a {...props} {href}>{@render children?.()}</a>
{/if}
