import type { PageComponent } from '@halogenhq/core';
import type { ComponentType } from 'react';

/** Loads one of Halogen's pages, whose props are its `PageComponent`'s props type. */
export type PageLoader = () => Promise<{ default: ComponentType<never> }>;

/** A loader for every page that the server renders: a page that `PageComponent` names and the map lacks fails `tsc`. */
export type PageMap = Record<PageComponent, PageLoader>;

/** Halogen's own pages, by the name that the server renders each one under. Each loads as a chunk of its own. */
export const pages = {
    'Halogen/Auth/Login': () => import('@/pages/Auth/Login'),
    'Halogen/Auth/RequestPasswordReset': () => import('@/pages/Auth/RequestPasswordReset'),
    'Halogen/Auth/ResetPassword': () => import('@/pages/Auth/ResetPassword'),
    'Halogen/Auth/Register': () => import('@/pages/Auth/Register'),
    'Halogen/Auth/EmailVerificationPrompt': () => import('@/pages/Auth/EmailVerificationPrompt'),
    'Halogen/Auth/MultiFactorChallenge': () => import('@/pages/Auth/MultiFactorChallenge'),
    'Halogen/Auth/SetUpRequiredMultiFactorAuthentication': () =>
        import('@/pages/Auth/SetUpRequiredMultiFactorAuthentication'),
    'Halogen/Auth/ConfirmPassword': () => import('@/pages/Auth/ConfirmPassword'),
    'Halogen/Dashboard': () => import('@/pages/Dashboard'),
    'Halogen/Error': () => import('@/pages/Error'),
    'Halogen/Pages/Show': () => import('@/pages/Pages/Show'),
    'Halogen/Resources/Index': () => import('@/pages/Resources/Index'),
    'Halogen/Resources/Create': () => import('@/pages/Resources/Create'),
    'Halogen/Resources/Edit': () => import('@/pages/Resources/Edit'),
    'Halogen/Resources/View': () => import('@/pages/Resources/View'),
    'Halogen/Resources/Related': () => import('@/pages/Resources/Related'),
    'Halogen/Activity/Index': () => import('@/pages/Activity/Index'),
    'Halogen/OAuth/Authorize': () => import('@/pages/OAuth/Authorize'),
} satisfies PageMap;

/** Whether `name` is one of Halogen's own pages. */
export function isHalogenPage(name: string): name is PageComponent {
    return Object.hasOwn(pages, name);
}
