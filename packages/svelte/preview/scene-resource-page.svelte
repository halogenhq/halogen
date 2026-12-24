<script lang="ts">
    import { isScene, type DashboardScene, type ResourcePageScene } from '@halogenhq/conformance/scene';
    import { usePage } from '@inertiajs/svelte';
    import type { Component } from 'svelte';
    import * as Dashboard from '@/pages/Dashboard.svelte';
    import * as Create from '@/pages/Resources/Create.svelte';
    import * as Edit from '@/pages/Resources/Edit.svelte';
    import * as Index from '@/pages/Resources/Index.svelte';
    import * as View from '@/pages/Resources/View.svelte';
    import type { PageLayout } from '@/types';

    // A resource's page or a dashboard's, under its layout, as Inertia draws it.
    let { scene }: { scene: ResourcePageScene | DashboardScene } = $props();
    const page = usePage();
    const module = $derived(
        isScene(scene, 'resourcePage')
            ? { index: Index, create: Create, edit: Edit, view: View }[scene.resourcePage]
            : Dashboard,
    ) as unknown as { default: Component<any>; layout: (props: object) => PageLayout };
    const Page = $derived(module.default);
    const [Layout, layoutProps] = $derived(module.layout(page.props));
</script>

<Layout {...layoutProps}><Page {...page.props} /></Layout>
