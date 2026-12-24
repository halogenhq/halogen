<script lang="ts">
    import { pageAddress } from '@halogenhq/core';
    import { isOtherOrigin } from '@halogenhq/core/tenant-menu';
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    // Another origin, such as another tenant's domain, loads in full.
    let {
        href,
        class: className,
        onclick,
        children,
    }: { href: string; class: string; onclick: () => void; children: Snippet } = $props();
</script>

{#if isOtherOrigin(href, pageAddress())}
    <a {href} class={className} {onclick}>{@render children()}</a>
{:else}
    <Link {href} class={className} {onclick}>{@render children()}</Link>
{/if}
