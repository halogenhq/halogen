<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Only a panel with tenants draws the tenant menu.
    const TenantMenu = lazyPart(() => import('@/components/shell/tenant-menu/tenant-menu.svelte'), 'TenantMenu');
</script>

<script lang="ts">
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';

    let { placement }: { placement: 'sidebar' | 'topbar' } = $props();
</script>

<Suspense>
    {#snippet fallback()}
        <!-- As high as the menu's trigger, so that what follows it doesn't move as it arrives (UX-062). -->
        <Skeleton
            class={placement === 'sidebar' ? 'h-12 w-full group-data-[collapsible=icon]:size-8' : 'h-10 w-40 shrink-0'}
        />
    {/snippet}
    <TenantMenu {placement} />
</Suspense>
