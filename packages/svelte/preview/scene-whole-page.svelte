<script lang="ts">
    import { scenePage, type Scene } from '@halogenhq/conformance/scene';
    import { isMember } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { halogenPage, type PageModule } from '@/lib/panel-app';
    import type { LayoutProps, PageLayout } from '@/types';

    // The page that Inertia renders under the scene's component, in its layout, with the props of the scene's page.
    let { scene }: { scene: Scene } = $props();
    const page = usePage();
    // The error page of a guest has no layout, and a member's the panel's.
    const layoutOf = (module: PageModule): PageLayout | null => {
        const given = module.layout!(page.props) as PageLayout | LayoutProps;
        if (Array.isArray(given)) return given;
        return isMember(page.props) ? [AppLayout, given] : null;
    };
</script>

{#await halogenPage(scenePage(scene).component) then module}
    {const Page = $derived(module.default)}
    {const drawn = $derived(layoutOf(module))}
    {#if drawn}
        {const [Layout, layout] = $derived(drawn)}
        <Layout {...layout}><Page {...page.props} /></Layout>
    {:else}
        <Page {...page.props} />
    {/if}
{/await}
