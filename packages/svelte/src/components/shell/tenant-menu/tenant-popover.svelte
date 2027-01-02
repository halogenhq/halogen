<script lang="ts">
    import type { Action, PanelTenant, TenantMenu } from '@halogenhq/core';
    import CreditCardIcon from '@lucide/svelte/icons/credit-card';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import SettingsIcon from '@lucide/svelte/icons/settings';
    import { ActionRunnerModal } from '@/components/actions/action-runner';
    import { Button } from '@/components/patterns/button';
    import { RenderHook } from '@/components/render-hook';
    import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
    import { Separator } from '@/components/ui/separator';
    import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
    import { useTranslator } from '@/lib/i18n';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import { useTenantMenu } from '@/lib/use-tenant-menu.svelte';
    import TenantAvatar from './tenant-avatar.svelte';
    import TenantEntry from './tenant-entry.svelte';
    import TenantSwitcher from './tenant-switcher.svelte';
    import TenantTrigger from './tenant-trigger.svelte';

    let { tenant, menu, placement }: { tenant: PanelTenant; menu: TenantMenu; placement: 'sidebar' | 'topbar' } =
        $props();
    const t = useTranslator();
    const shell = useShellSidebar();
    const { runner, run } = useTenantMenu();
    let open = $state(false);
    let trigger: HTMLElement | null = null;

    const items = $derived([
        ...(menu.items ?? []).map((item) => ({ item, fallback: undefined })),
        ...(menu.profile ? [{ item: menu.profile, fallback: SettingsIcon }] : []),
        ...(menu.billing ? [{ item: menu.billing, fallback: CreditCardIcon }] : []),
    ]);

    function holdTrigger(element: HTMLElement) {
        trigger = element;
        return () => (trigger = null);
    }
    const close = () => void (open = false);

    // The modal outlives the menu, so the focus returns to the menu's trigger.
    function runFrom(action: Action) {
        close();
        run(action, trigger);
    }
</script>

<Popover bind:open>
    {#if placement === 'sidebar'}
        <SidebarMenu>
            <SidebarMenuItem>
                <PopoverTrigger {@attach holdTrigger}>
                    {#snippet render({ props })}
                        <SidebarMenuButton size="lg" {...props} class="data-open:bg-sidebar-accent">
                            <!-- On the rail alone, so the trigger's text is the tenant's name wherever the name shows. -->
                            {#if shell.collapsed}<TenantAvatar name={tenant.name} class="size-8" />{/if}
                            <TenantTrigger {tenant} muted="text-sidebar-foreground/70" />
                        </SidebarMenuButton>
                    {/snippet}
                </PopoverTrigger>
            </SidebarMenuItem>
        </SidebarMenu>
    {:else}
        <PopoverTrigger {@attach holdTrigger}>
            {#snippet render({ props })}
                <!-- As high as its placeholder, whether or not the tenant has a label line. -->
                <Button variant="ghost" {...props} class="h-10">
                    <TenantTrigger {tenant} muted="text-muted-foreground" />
                </Button>
            {/snippet}
        </PopoverTrigger>
    {/if}
    <PopoverContent class="min-w-56 gap-1 p-1" side="bottom" align="start">
        <PopoverTitle class="sr-only">{t('tenancy.menu.label')}</PopoverTitle>
        <RenderHook hook="tenantMenuItemsBefore" />
        {#if !menu.withoutSwitcher}<TenantSwitcher current={tenant} {open} onVisit={close} />{/if}
        {#if items.length > 0}
            {#if !menu.withoutSwitcher}<Separator />{/if}
            <ul>
                {#each items as { item, fallback } (item.action?.name ?? item.url)}
                    <TenantEntry {item} {fallback} onRun={runFrom} onVisit={close} />
                {/each}
            </ul>
        {/if}
        <RenderHook hook="tenantMenuItemsAfter" />
        {#if menu.registration}
            {#if !menu.withoutSwitcher || items.length > 0}<Separator />{/if}
            <ul>
                <TenantEntry item={menu.registration} fallback={PlusIcon} onRun={runFrom} onVisit={close} />
            </ul>
        {/if}
    </PopoverContent>
</Popover>
<ActionRunnerModal {runner} />
