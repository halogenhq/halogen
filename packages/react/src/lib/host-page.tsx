import {
    breadcrumbItems,
    translator,
    type CustomPageProps,
    type SharedProps,
    type SubNavigationItem,
} from '@halogenhq/core';
import { describeMissing, registeredElement, registeredPage } from '@halogenhq/core/registry';
import { setLayoutProps, usePage } from '@inertiajs/react';
import { createElement, type ComponentType, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { HostElement } from '@/components/host-element';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import { pages } from '@/lib/pages';
import type { CustomPage } from '@/lib/registry';
import type { PageLayout } from '@/types';

type HostPage = ComponentType<CustomPageProps<never>> & {
    layout: (props: CustomPageProps<never> & SharedProps) => PageLayout;
};

// A stable wrapper keeps a host page mounted across visits.
const hostPages = new Map<string, HostPage>();

// Loaded with the first host page that has header actions, since the shell draws no action of its own.
const PageHeaderActions = lazyExport(() => import('@/components/actions/page-header-actions'), 'PageHeaderActions');

// Loaded with the first host page in a cluster.
const SubNavigation = lazyExport(() => import('@/components/sub-navigation'), 'SubNavigation');

function HostContent({ items, children }: { items?: SubNavigationItem[]; children: ReactNode }) {
    if (!items?.length) return children;
    return (
        <Suspense>
            <SubNavigation items={items}>{children}</SubNavigation>
        </Suspense>
    );
}

// Inertia treats a layout function with a prototype as a component.
const hostLayout =
    (layout?: CustomPage<never>['layout']) =>
    (props: CustomPageProps<never> & SharedProps): PageLayout => {
        const own = layout?.(props) ?? { title: props.title, maxContentWidth: props.maxContentWidth };
        const server = props.headerActions?.length ? (
            <Suspense>
                <PageHeaderActions actions={props.headerActions} states={props.actionStates ?? {}} />
            </Suspense>
        ) : undefined;
        return [
            AppLayout,
            {
                ...own,
                breadcrumbs: own.breadcrumbs ?? breadcrumbItems(props.breadcrumbs),
                actions:
                    own.actions && server ? (
                        <>
                            {own.actions}
                            {server}
                        </>
                    ) : (
                        (own.actions ?? server)
                    ),
            },
        ];
    };

export async function hostPage(name: string): Promise<ComponentType> {
    const made = hostPages.get(name);
    if (made) return made as ComponentType;
    let wrapper: HostPage;
    if (registeredElement(name)) {
        wrapper = Object.assign(
            ({ title, maxContentWidth, props, subNavigation }: CustomPageProps<never>) => (
                <HostContent items={subNavigation}>
                    <Suspense>
                        <HostElement name={name} props={{ title, maxContentWidth, props }} onLayout={setLayoutProps} />
                    </Suspense>
                </HostContent>
            ),
            { layout: hostLayout() },
        );
    } else {
        const load = registeredPage(name);
        if (!load) return missingPage(name, false);
        let page: CustomPage<never>;
        try {
            page = (await load()).default as CustomPage<never>;
        } catch (error) {
            console.error(`halogen: the code of the page ${name} failed to load:`, error);
            return missingPage(name, true);
        }
        wrapper = Object.assign(
            (props: CustomPageProps<never>) => (
                <HostContent items={props.subNavigation}>{createElement(page, props)}</HostContent>
            ),
            { layout: hostLayout(page.layout) },
        );
    }
    hostPages.set(name, wrapper);
    return wrapper as ComponentType;
}

async function missingPage(name: string, isBroken: boolean): Promise<ComponentType> {
    const { default: ErrorPage } = await pages['Halogen/Error']();
    const error = { status: 404, message: '' };
    const describe = (props: SharedProps) =>
        describeMissing(translator(props), name, props.panel.assetModules ?? [], isBroken);
    return Object.assign(() => <ErrorPage error={error} description={describe(usePage().props)} />, {
        layout: (props: SharedProps): PageLayout => [
            AppLayout,
            ErrorPage.layout({ ...props, error, description: describe(props) }),
        ],
    });
}
