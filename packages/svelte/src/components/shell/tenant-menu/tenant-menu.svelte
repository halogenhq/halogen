<script lang="ts">
    import { RenderHook } from '@/components/render-hook';
    import { usePanel } from '@/lib/panel-context.svelte';
    import TenantPopover from './tenant-popover.svelte';

    // A search field can't sit in a menu, whose items take the focus from it, so this is a popover.
    let { placement }: { placement: 'sidebar' | 'topbar' } = $props();
    const panel = usePanel();
    const tenant = $derived(panel.current.tenant);
</script>

{#if tenant?.menu}
    <RenderHook hook="tenantMenuBefore" />
    <TenantPopover {tenant} menu={tenant.menu} {placement} />
    <RenderHook hook="tenantMenuAfter" />
{/if}
