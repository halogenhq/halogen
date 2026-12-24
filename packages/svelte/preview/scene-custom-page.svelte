<script lang="ts">
    import type { CustomPageScene } from '@halogenhq/conformance/scene';
    import type { HalogenLayoutDetail } from '@halogenhq/core';
    import PageHeaderActions from '@/components/actions/page-header-actions.svelte';
    import HostElement from '@/components/host-element.svelte';
    import Suspense from '@/components/suspense.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { allowed } from './scene-page';

    // The page takes its title from the element's `halogen-layout`.
    let { scene }: { scene: CustomPageScene } = $props();
    let asked = $state.raw<HalogenLayoutDetail>();
    const page = $derived(scene.page);
    const { title, maxContentWidth, headerActions } = $derived(page.props);
</script>

{#snippet actions()}<PageHeaderActions actions={headerActions} states={allowed(headerActions)} />{/snippet}

<AppLayout {title} {maxContentWidth} actions={headerActions.length > 0 ? actions : undefined} {...asked}>
    <Suspense>
        <HostElement
            name={page.component}
            props={{ title, maxContentWidth, props: page.props.props }}
            onLayout={(detail) => (asked = { ...asked, ...detail })}
        />
    </Suspense>
</AppLayout>
