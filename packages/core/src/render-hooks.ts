import type { PageComponent, RenderHookComponent } from './contract.gen';

// The page's component and the slug of its resource, if any, which a render hook's component names its pages by.
export type Place = { component: string; resource: string | undefined };

export function placeOf({ component, props }: { component: string; props: object }): Place {
    const { resource } = props as { resource?: { slug?: string } };
    return { component, resource: resource?.slug };
}

// The render hooks' components that `place` shows.
export function renderHooksAt(hooks: RenderHookComponent[] | undefined, { component, resource }: Place) {
    return (hooks ?? []).filter(
        (item) =>
            (!item.pages?.length || item.pages.includes(component as PageComponent)) &&
            (!item.resources?.length || (resource !== undefined && item.resources.includes(resource))),
    );
}
