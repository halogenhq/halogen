<script lang="ts">
    import { scenePage, type Scene } from '@halogenhq/conformance/scene';
    import { usePage } from '@inertiajs/svelte';
    import { halogenPage, type PageModule } from '@/lib/panel-app';
    import type { PageLayout } from '@/types';

    // The page that Inertia renders under the scene's component, in its layout, with the props of the scene's page.
    let { scene }: { scene: Scene } = $props();
    const page = usePage();
    const layoutOf = ({ layout }: PageModule) => layout!(page.props) as PageLayout;
</script>

{#await halogenPage(scenePage(scene).component) then module}
    {@const Page = module.default}
    {@const [Layout, layout] = layoutOf(module)}
    <Layout {...layout}><Page {...page.props} /></Layout>
{/await}
