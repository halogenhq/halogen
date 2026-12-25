import {
    breadcrumbItems,
    reportFailure,
    translator,
    type CustomPageProps,
    type HalogenLayoutDetail,
    type SharedProps,
} from '@halogenhq/core';
import { describeMissing, hasFailedModule, registeredElement, registeredPage } from '@halogenhq/core/registry';
import { setLayoutProps, usePage } from '@inertiajs/vue3';
import { defineComponent, Fragment, h, type Component } from 'vue';
import HostBoundary from '@/components/host-boundary.vue';
import HostContent from '@/components/host-content.vue';
import HostElement from '@/components/host-element.vue';
import AppLayout from '@/layouts/app-layout.vue';
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import type { CustomPage } from '@/lib/registry';
import { suspended } from '@/lib/suspended';
import ErrorPage, { errorLayout } from '@/pages/Error.vue';
import type { PageLayout } from '@/types';

type Props = CustomPageProps<unknown> & SharedProps;

// A stable wrapper keeps a host page mounted across visits.
const hostPages = new Map<string, Component>();

// The shell draws no action of its own.
const PageHeaderActions = lazyPart(chunks.headerActions);

const hostLayout =
    (layout?: CustomPage['layout']) =>
    (props: Props): PageLayout => {
        const own = layout?.(props) ?? { title: props.title, maxContentWidth: props.maxContentWidth };
        const { headerActions, actionStates } = props;
        const server = headerActions?.length
            ? suspended(() => h(PageHeaderActions, { actions: headerActions, states: actionStates ?? {} }))
            : undefined;
        return [
            AppLayout,
            {
                ...own,
                breadcrumbs: own.breadcrumbs ?? breadcrumbItems(props.breadcrumbs),
                actions: own.actions && server ? h(Fragment, [own.actions, server]) : (own.actions ?? server),
            },
        ];
    };

// Under the page's sub-navigation, with the page's props as Inertia gives them.
function wrapped(draw: (props: Props) => unknown, layout: (props: Props) => PageLayout): Component {
    return defineComponent({
        name: 'HostPage',
        inheritAttrs: false,
        layout,
        setup:
            (_, { attrs }) =>
            () => {
                const props = attrs as unknown as Props;
                return h(HostContent, { items: props.subNavigation }, { default: () => draw(props) });
            },
    });
}

export async function hostPage(name: string): Promise<Component> {
    const made = hostPages.get(name);
    if (made) return made;
    let wrapper: Component;
    if (registeredElement(name)) {
        wrapper = wrapped(
            ({ title, maxContentWidth, props }) =>
                h(HostBoundary, { name }, () =>
                    h(HostElement, {
                        name,
                        props: { title, maxContentWidth, props },
                        onLayout: (detail: HalogenLayoutDetail) => setLayoutProps(detail),
                    }),
                ),
            hostLayout(),
        );
    } else {
        const load = registeredPage(name);
        if (!load) return missingPage(name, false);
        let page: CustomPage;
        try {
            page = (await load()).default as CustomPage;
        } catch (cause) {
            reportFailure(new Error(`halogen: the code of the page ${name} failed to load`, { cause }));
            return missingPage(name, true);
        }
        // As Inertia does of a page, so that the props that it doesn't declare stay off its element.
        if (typeof page === 'object') page.inheritAttrs = !!page.inheritAttrs;
        wrapper = wrapped((props) => h(page, props), hostLayout(page.layout));
    }
    hostPages.set(name, wrapper);
    return wrapper;
}

function missingPage(name: string, isBroken: boolean): Component {
    const describe = (props: SharedProps) => {
        const modules = props.panel.assetModules ?? [];
        return {
            error: { status: 404, message: '' },
            description: describeMissing(translator(props), name, modules, isBroken),
            loadFailed: isBroken || hasFailedModule(name, modules),
        };
    };
    return defineComponent({
        name: 'MissingPage',
        inheritAttrs: false,
        layout: (props: SharedProps): PageLayout => [AppLayout, errorLayout({ ...props, ...describe(props) })],
        setup() {
            const page = usePage();
            return () => h(ErrorPage, describe(page.props));
        },
    });
}
