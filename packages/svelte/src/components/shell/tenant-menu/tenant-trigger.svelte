<script lang="ts">
    import type { PanelTenant } from '@halogenhq/core';
    import ChevronsUpDownIcon from '@lucide/svelte/icons/chevrons-up-down';
    import { cn } from '@/lib/cn';

    // The brand row above already shows the logo, which a tenant's avatar often repeats, so the trigger names the tenant
    // alone. The rail has no room for the name, and shows its initials there instead. The label is muted in the tone of
    // the surface under the trigger, which the sidebar's accent replaces as it opens.
    let { tenant, muted }: { tenant: PanelTenant; muted: string } = $props();
</script>

<span class="grid flex-1 text-start text-sm leading-tight">
    {#if tenant.label}<span class={cn('truncate text-xs', muted)}>{tenant.label}</span>{/if}
    <span class="truncate font-medium">{tenant.name}</span>
</span>
<ChevronsUpDownIcon aria-hidden="true" class="ms-auto size-4" />
