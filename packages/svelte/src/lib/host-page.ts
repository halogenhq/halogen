import { breadcrumbItems, reportFailure, type CustomPageProps, type SharedProps } from '@halogenhq/core';
import { registeredElement, registeredPage } from '@halogenhq/core/registry';
import type { Component } from 'svelte';
import { hostActions } from '@/components/host-page/host-actions.svelte';
import HostPage from '@/components/host-page/host-page.svelte';
import MissingPage, { layoutOfMissing } from '@/components/host-page/missing-page.svelte';
import AppLayout from '@/layouts/app-layout.svelte';
import { setHostLayout } from '@/lib/host-layout';
import type { PageModule } from '@/lib/panel-app';
import type { CustomPage } from '@/lib/registry';
import type { PageLayout } from '@/types';

type Props = CustomPageProps<unknown> & SharedProps;

// A stable module keeps a host page mounted across visits.
const hostPages = new Map<string, PageModule>();

const layoutWith =
    (layout: CustomPage['layout']) =>
    (props: Props): PageLayout => {
        const own = layout?.(props) ?? { title: props.title, maxContentWidth: props.maxContentWidth };
        return [
            AppLayout,
            {
                ...own,
                breadcrumbs: own.breadcrumbs ?? breadcrumbItems(props.breadcrumbs),
                actions: props.headerActions?.length ? hostActions : own.actions,
            },
        ];
    };

// `component` with `given` beside the page's own props, as a component of its own.
function bound<Given extends object>(component: Component<Given & { props: Props }>, given: Given): Component<any> {
    return (internals, props) => component(internals, { ...given, props });
}

export async function hostPage(name: string): Promise<PageModule> {
    const made = hostPages.get(name);
    if (made) return made;
    let page: CustomPage | undefined;
    if (!registeredElement(name)) {
        const load = registeredPage(name);
        if (!load) return missingPage(name, false);
        try {
            page = (await load()) as CustomPage;
        } catch (cause) {
            reportFailure(new Error(`halogen: the code of the page ${name} failed to load`, { cause }));
            return missingPage(name, true);
        }
    }
    setHostLayout(name, page?.layout);
    const module = { default: bound(HostPage, { name, Page: page?.default }), layout: layoutWith(page?.layout) };
    hostPages.set(name, module);
    return module;
}

async function missingPage(name: string, isBroken: boolean): Promise<PageModule> {
    const page = await import('@/pages/Error.svelte');
    return {
        default: bound(MissingPage, { page, name, isBroken }),
        layout: (props: SharedProps): PageLayout => [AppLayout, layoutOfMissing(page, props, name, isBroken)],
    };
}
