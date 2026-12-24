import type { PageComponent } from '@halogenhq/core';
import type { Component } from 'svelte';
import type { LayoutProps, PageLayout } from '@/types';

// The page's props are its `PageComponent`'s props type. Its `layout` names the layout that it imports, so that the root
// view preloads both, but the error page's, which depends on who sees it.
type Page<Layout> = { default: Component<any>; layout: (props: never) => Layout };

// A page that `PageComponent` names and the map lacks fails `svelte-check`.
export type PageMap = {
    [Name in PageComponent]: () => Promise<Page<Name extends 'Halogen/Error' ? LayoutProps : PageLayout>>;
};

// By the name that the server renders each page under, each a chunk of its own.
export const pages = {
    'Halogen/Auth/Login': () => import('@/pages/Auth/Login.svelte'),
    'Halogen/Auth/RequestPasswordReset': () => import('@/pages/Auth/RequestPasswordReset.svelte'),
    'Halogen/Auth/ResetPassword': () => import('@/pages/Auth/ResetPassword.svelte'),
    'Halogen/Auth/Register': () => import('@/pages/Auth/Register.svelte'),
    'Halogen/Auth/EmailVerificationPrompt': () => import('@/pages/Auth/EmailVerificationPrompt.svelte'),
    'Halogen/Auth/MultiFactorChallenge': () => import('@/pages/Auth/MultiFactorChallenge.svelte'),
    'Halogen/Auth/SetUpRequiredMultiFactorAuthentication': () =>
        import('@/pages/Auth/SetUpRequiredMultiFactorAuthentication.svelte'),
    'Halogen/Auth/ConfirmPassword': () => import('@/pages/Auth/ConfirmPassword.svelte'),
    'Halogen/Dashboard': () => import('@/pages/Dashboard.svelte'),
    'Halogen/Error': () => import('@/pages/Error.svelte'),
    'Halogen/Pages/Show': () => import('@/pages/Pages/Show.svelte'),
    'Halogen/Resources/Index': () => import('@/pages/Resources/Index.svelte'),
    'Halogen/Resources/Create': () => import('@/pages/Resources/Create.svelte'),
    'Halogen/Resources/Edit': () => import('@/pages/Resources/Edit.svelte'),
    'Halogen/Resources/View': () => import('@/pages/Resources/View.svelte'),
    'Halogen/Resources/Related': () => import('@/pages/Resources/Related.svelte'),
    'Halogen/Activity/Index': () => import('@/pages/Activity/Index.svelte'),
    'Halogen/OAuth/Authorize': () => import('@/pages/OAuth/Authorize.svelte'),
    'Halogen/Screens/Index': () => import('@/pages/Screens/Index.svelte'),
    'Halogen/Screens/Show': () => import('@/pages/Screens/Show.svelte'),
} satisfies PageMap;

export function isHalogenPage(name: string): name is PageComponent {
    return Object.hasOwn(pages, name);
}
