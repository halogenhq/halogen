import {
    breadcrumbItems,
    reportFailure,
    translator,
    type CustomPageProps,
    type SharedProps,
    type SubNavigationItem,
} from '@halogenhq/core';
import { describeMissing, hasFailedModule, registeredElement, registeredPage } from '@halogenhq/core/registry';
import { setLayoutProps, usePage } from '@inertiajs/react';
import { createElement, type ComponentType, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { HostBoundary } from '@/components/host-component';
import { HostElement } from '@/components/host-element';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { pages } from '@/lib/pages';
import type { CustomPage } from '@/lib/registry';
import type { PageLayout } from '@/types';

type HostPage = ComponentType<any> & { layout: (props: any) => PageLayout };

// A stable wrapper keeps a host page mounted across visits.
const hostPages = new Map<string, HostPage>();

// The shell draws no action of its own.
const PageHeaderActions = lazyExport(chunks.headerActions, 'PageHeaderActions');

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
    if (made) return made;
    let wrapper: HostPage;
    if (registeredElement(name)) {
        wrapper = Object.assign(
            ({ title, maxContentWidth, props, subNavigation }: CustomPageProps<never>) => (
                <HostContent items={subNavigation}>
                    <HostBoundary name={name}>
                        <Suspense>
                            <HostElement
                                name={name}
                                props={{ title, maxContentWidth, props }}
                                onLayout={setLayoutProps}
                            />
                        </Suspense>
                    </HostBoundary>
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
        } catch (cause) {
            reportFailure(new Error(`halogen: the code of the page ${name} failed to load`, { cause }));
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
    return wrapper;
}

async function missingPage(name: string, isBroken: boolean): Promise<ComponentType> {
    const { default: ErrorPage } = await pages['Halogen/Error']();
    const error = { status: 404, message: '' };
    const describe = (props: SharedProps) => {
        const modules = props.panel.assetModules ?? [];
        return {
            error,
            description: describeMissing(translator(props), name, modules, isBroken),
            loadFailed: isBroken || hasFailedModule(name, modules),
        };
    };
    return Object.assign(() => <ErrorPage {...describe(usePage().props)} />, {
        layout: (props: SharedProps): PageLayout => [AppLayout, ErrorPage.layout({ ...props, ...describe(props) })],
    });
}
