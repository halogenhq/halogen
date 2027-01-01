<script module lang="ts">
    import type { ScreensShowProps, SharedProps } from '@halogenhq/core';
    import SharedScreenDescription from '@/components/shared-screen-description.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = ({ view, saved }: ScreensShowProps & SharedProps): PageLayout => [
        AppLayout,
        {
            title: view.title,
            description: saved && !saved.isOwn ? shared : view.description,
            actions,
        },
    ];
</script>

<script lang="ts">
    import { usePage } from '@inertiajs/svelte';
    import ScreenActions from '@/components/screens/screen-actions.svelte';
    import ScreenView from '@/components/screens/screen-view.svelte';

    // A saved screen, or one of a conversation that nobody saved, resolved for the viewer.
    let { view }: ScreensShowProps = $props();
</script>

{#snippet shared()}<SharedScreenDescription />{/snippet}

{#snippet actions()}
    {const { saved, source } = $derived(usePage<Pick<ScreensShowProps, 'saved' | 'source'>>().props)}
    <ScreenActions {saved} {source} />
{/snippet}

<ScreenView {view} place="page" />
