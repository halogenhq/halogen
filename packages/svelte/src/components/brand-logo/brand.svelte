<script lang="ts">
    import type { Panel } from '@halogenhq/core';
    import BrandLogo from './brand-logo.svelte';
    import BrandMonogram from './brand-monogram.svelte';

    // The panel's logo, or its monogram and name, above a page that has no sidebar.
    let { panel }: { panel: Panel } = $props();
</script>

{#if panel.brandLogo}
    <BrandLogo {panel} class="min-w-0 object-contain object-left rtl:object-right" />
{:else}
    <div class="flex min-w-0 items-center gap-2.5 text-sm font-semibold wrap-anywhere">
        <BrandMonogram {panel} />
        {panel.brandName}
    </div>
{/if}
