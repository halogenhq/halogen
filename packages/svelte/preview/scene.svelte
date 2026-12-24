<script lang="ts">
    import type { Scene } from '@halogenhq/conformance/scene';
    import type { Component } from 'svelte';
    import OpenedScene from './opened-scene.svelte';
    import { pressesOf } from './scene-view';

    // A scene of `@halogenhq/conformance`, drawn with the components that the panel's pages draw it with (`sceneView`),
    // on a page of the panel without a server.
    let { scene, View }: { scene: Scene; View: Component<{ scene: Scene }> } = $props();
    const press = $derived(pressesOf(scene));
</script>

{#if press}
    <OpenedScene {press}><View {scene} /></OpenedScene>
{:else}
    <View {scene} />
{/if}
