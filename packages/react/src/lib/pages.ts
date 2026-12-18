import type { PageComponent } from '@halogenhq/core';
import type { ComponentType } from 'react';
import type { LayoutProps, PageLayout } from '@/types';

// The page's props are its `PageComponent`'s props type. Its `layout` names the layout that it imports, so that the root
// view preloads both, but the error page's, which depends on who sees it.
type Page<Layout> = { default: ComponentType<never> & { layout: (props: never) => Layout } };

// A page that `PageComponent` names and the map lacks fails `tsc`.
export type PageMap = {
    [Name in PageComponent]: () => Promise<Page<Name extends 'Halogen/Error' ? LayoutProps : PageLayout>>;
};

// By the name that the server renders each page under, each a chunk of its own.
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
    'Halogen/Screens/Index': () => import('@/pages/Screens/Index'),
    'Halogen/Screens/Show': () => import('@/pages/Screens/Show'),
} satisfies PageMap;

export function isHalogenPage(name: string): name is PageComponent {
    return Object.hasOwn(pages, name);
}
