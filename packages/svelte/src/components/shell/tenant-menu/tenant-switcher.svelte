<script lang="ts">
    import type { PanelTenant } from '@halogenhq/core';
    import { filterTenants, isTenantSearchable } from '@halogenhq/core/tenant-menu';
    import CheckIcon from '@lucide/svelte/icons/check';
    import { Input } from '@/components/ui/input';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useTenants } from '@/lib/use-tenant-menu.svelte';
    import { ENTRY } from './entry';
    import TenantAvatar from './tenant-avatar.svelte';
    import TenantLink from './tenant-link.svelte';

    // The current tenant leads, checked, and the others follow under "Switch to".
    let { current, open, onVisit }: { current: PanelTenant; open: boolean; onVisit: () => void } = $props();
    const t = useTranslator();
    const heading = $props.id();
    const tenants = useTenants(() => open);
    let search = $state('');
    const all = $derived(tenants.current);
    const isSearchable = $derived(!!all && isTenantSearchable(all));
    const shown = $derived(all && isSearchable ? filterTenants(all, search) : (all ?? []));
</script>

{#if !all}
    <div class="flex flex-col gap-1 p-1" aria-busy="true" aria-label={t('controls.pending')}>
        <Skeleton class="h-6 w-full" />
        <Skeleton class="h-6 w-3/4" />
    </div>
{:else if all.length > 0}
    <div class="flex flex-col gap-1">
        <p aria-current="true" class={cn(ENTRY, 'pointer-events-none')}>
            <TenantAvatar name={current.name} avatarUrl={current.avatarUrl} class="size-6" />
            <span class="truncate">{current.name}</span>
            <CheckIcon aria-hidden="true" class="ms-auto size-4" />
        </p>
        {#if isSearchable}
            <Input
                type="search"
                bind:value={search}
                aria-label={t('tenancy.menu.search.label')}
                placeholder={t('tenancy.menu.search.placeholder')}
            />
        {/if}
        <p class="px-1.5 py-1 text-xs text-muted-foreground" id={heading}>{t('tenancy.menu.switch')}</p>
        {#if shown.length === 0}
            <p class="px-1.5 py-1 text-sm text-muted-foreground" role="status">{t('tenancy.menu.search.empty')}</p>
        {:else}
            <ul aria-labelledby={heading}>
                {#each shown as tenant (tenant.url)}
                    <li>
                        <TenantLink href={tenant.url} class={ENTRY} onclick={onVisit}>
                            <TenantAvatar name={tenant.name} avatarUrl={tenant.avatarUrl} class="size-6" />
                            <span class="truncate">{tenant.name}</span>
                        </TenantLink>
                    </li>
                {/each}
            </ul>
        {/if}
    </div>
{/if}
