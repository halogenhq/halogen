import type { Page, SharedPageProps } from '@inertiajs/core';
import { createContext, use } from 'react';

export type SharedPage = Page<SharedPageProps>;

// Inertia shares its page through a context that it doesn't export. A test that counts what a response renders mocks
// Inertia's `usePage` with this one, and unmocks `@/lib/panel-context`.
export const PageContext = createContext<SharedPage | null>(null);

export function usePage(): SharedPage {
    const page = use(PageContext);
    if (!page) throw new Error('The test renders outside a PageContext.');
    return page;
}

// A partial reload's page, which keeps the props that it didn't ask for as they are.
export function reload(page: SharedPage, props: Record<string, unknown>): SharedPage {
    return { ...page, props: { ...page.props, ...props } };
}

// A visit's page, whose props come anew as JSON, but for the catalog, which the browser keeps.
export function visit(page: SharedPage, props: Record<string, unknown> = {}): SharedPage {
    const { translations, ...rest } = page.props;
    return { ...page, props: { ...JSON.parse(JSON.stringify(rest)), translations, ...props } };
}
