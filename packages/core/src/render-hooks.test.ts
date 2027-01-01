import { expect, it } from 'vitest';
import type { RenderHookComponent } from './contract.gen';
import { renderHooksOn } from './render-hooks';

it('names the components of every hook on a page, which the page waits for as it loads', () => {
    const everywhere: RenderHookComponent = { hook: 'sidebarNavEnd', component: 'Notice', props: null };
    const onPosts: RenderHookComponent = { ...everywhere, hook: 'contentAfter', resources: ['posts'] };
    const onTags: RenderHookComponent = { ...onPosts, resources: ['tags'] };
    const onLists: RenderHookComponent = { ...everywhere, pages: ['Halogen/Resources/Index'] };
    const props = { panel: { renderHooks: [everywhere, onPosts, onTags, onLists] }, resource: { slug: 'posts' } };
    expect(renderHooksOn({ component: 'Halogen/Resources/Edit', props })).toEqual([everywhere, onPosts]);
    expect(renderHooksOn({ component: 'Halogen/Auth/Login', props: {} })).toEqual([]);
});
