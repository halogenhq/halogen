<script lang="ts">
    import type { Panel } from '@halogenhq/core';
    import { cn } from '@/lib/cn';

    let { panel, class: className }: { panel: Panel; class?: string } = $props();
    const height = $derived(panel.brandLogoHeight ?? '1.5rem');
    const dark = $derived(panel.darkModeBrandLogo);
</script>

<img
    src={panel.brandLogo ?? undefined}
    alt={panel.brandName}
    style:height
    data-halogen-brand-logo={dark ? 'light' : undefined}
    class={cn('w-auto', dark && 'dark:hidden', className)}
/>
{#if dark}
    <img
        src={dark}
        alt={panel.brandName}
        style:height
        data-halogen-brand-logo="dark"
        class={cn('hidden w-auto dark:block', className)}
    />
{/if}
