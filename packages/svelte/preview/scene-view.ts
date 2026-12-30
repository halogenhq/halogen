import { isScene, sceneKind, type Scene, type SceneKind } from '@halogenhq/conformance/scene';
import type { Component } from 'svelte';

// Each kind's from a chunk of its own, so that a frame loads the components of the scene that it draws alone.
const views: Record<SceneKind, () => Promise<{ default: Component<any> }>> = {
    action: () => import('./scene-action.svelte'),
    customPage: () => import('./scene-custom-page.svelte'),
    dashboard: () => import('./scene-whole-page.svelte'),
    form: () => import('./scene-form.svelte'),
    infolist: () => import('./scene-infolist.svelte'),
    list: () => import('./scene-list.svelte'),
    menu: () => import('./scene-menu.svelte'),
    notification: () => import('./scene-toasts.svelte'),
    renderHook: () => import('./scene-render-hook.svelte'),
    page: () => import('./scene-whole-page.svelte'),
    resourcePage: () => import('./scene-whole-page.svelte'),
    widgets: () => import('./scene-widgets.svelte'),
};

export async function sceneView(scene: Scene): Promise<Component<{ scene: Scene }>> {
    return (await views[sceneKind(scene)]()).default;
}

// The buttons that the scene presses, in order.
export function pressesOf(scene: Scene): string[] | undefined {
    return !isScene(scene, 'notification') && 'props' in scene ? scene.props?.press : undefined;
}
