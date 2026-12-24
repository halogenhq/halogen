<script lang="ts">
    import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
    import { SidebarProvider } from '@/components/ui/sidebar';
    import Owner from '@/test/side-panel-owner.svelte';

    let { owners }: { owners: string[] } = $props();
</script>

<SidebarProvider>
    <SidePanelProvider>
        <SidePanelDock>
            {#each owners as title (title)}<Owner {title} />{/each}
        </SidePanelDock>
    </SidePanelProvider>
</SidebarProvider>
