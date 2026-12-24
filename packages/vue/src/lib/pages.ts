import type { PageComponent } from '@halogenhq/core';
import type { Component } from 'vue';

// Each page's `layout` option names the layout that it imports, so that the root view preloads both, but the error
// page's, which depends on who sees it. A page that `PageComponent` names and the map lacks fails `vue-tsc`.
export type PageMap = Record<PageComponent, () => Promise<{ default: Component }>>;

// By the name that the server renders each page under, each a chunk of its own.
export const pages = {
    'Halogen/Auth/Login': () => import('@/pages/Auth/Login.vue'),
    'Halogen/Auth/RequestPasswordReset': () => import('@/pages/Auth/RequestPasswordReset.vue'),
    'Halogen/Auth/ResetPassword': () => import('@/pages/Auth/ResetPassword.vue'),
    'Halogen/Auth/Register': () => import('@/pages/Auth/Register.vue'),
    'Halogen/Auth/EmailVerificationPrompt': () => import('@/pages/Auth/EmailVerificationPrompt.vue'),
    'Halogen/Auth/MultiFactorChallenge': () => import('@/pages/Auth/MultiFactorChallenge.vue'),
    'Halogen/Auth/SetUpRequiredMultiFactorAuthentication': () =>
        import('@/pages/Auth/SetUpRequiredMultiFactorAuthentication.vue'),
    'Halogen/Auth/ConfirmPassword': () => import('@/pages/Auth/ConfirmPassword.vue'),
    'Halogen/Dashboard': () => import('@/pages/Dashboard.vue'),
    'Halogen/Error': () => import('@/pages/Error.vue'),
    'Halogen/Pages/Show': () => import('@/pages/Pages/Show.vue'),
    'Halogen/Resources/Index': () => import('@/pages/Resources/Index.vue'),
    'Halogen/Resources/Create': () => import('@/pages/Resources/Create.vue'),
    'Halogen/Resources/Edit': () => import('@/pages/Resources/Edit.vue'),
    'Halogen/Resources/View': () => import('@/pages/Resources/View.vue'),
    'Halogen/Resources/Related': () => import('@/pages/Resources/Related.vue'),
    'Halogen/Activity/Index': () => import('@/pages/Activity/Index.vue'),
    'Halogen/OAuth/Authorize': () => import('@/pages/OAuth/Authorize.vue'),
    'Halogen/Screens/Index': () => import('@/pages/Screens/Index.vue'),
    'Halogen/Screens/Show': () => import('@/pages/Screens/Show.vue'),
} satisfies PageMap;

export function isHalogenPage(name: string): name is PageComponent {
    return Object.hasOwn(pages, name);
}
