<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded when first opened, since a page shows neither until the user asks for it.
const CommandPalette = lazyPart(() => import('@/components/shell/command-palette/command-palette.vue'));
const ShortcutSheet = lazyPart(() => import('@/components/shell/shortcut-sheet/shortcut-sheet.vue'));

// Field ids are column names, so the skip link's target is prefixed.
const CONTENT_ID = 'halogen-content';
</script>

<script setup lang="ts">
import {
    hasLoadedProp,
    pageWidth,
    navigationPlace,
    watchSlowVisits,
    type BreadcrumbItem,
    type SubNavigationItem,
    type Width,
} from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/vue3';
import { prepareAnnouncements } from '@ui-sdk/core';
import { computed, onBeforeUnmount, onMounted, reactive, ref, shallowRef, watch, type VNode } from 'vue';
import { ActionProgress } from '@/components/action-progress';
import { AssistantOwner } from '@/components/assistant/assistant-button';
import { EnvironmentLine } from '@/components/environment-indicator';
import ErrorBoundary from '@/components/error-boundary.vue';
import ImpersonationBanner from '@/components/impersonation-banner.vue';
import NetworkStatus from '@/components/network-status.vue';
import PageFailed from '@/components/page-failed.vue';
import { PageActionsBar, PageActionsRegion, providePageDock } from '@/components/patterns/page-header';
import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
import { needsHeadingProps, RenderHook, renderHooksOn, useRenderHook } from '@/components/render-hook';
import { AppSidebar } from '@/components/shell/app-sidebar';
import { AppSidebarHeader, paletteKeys } from '@/components/shell/app-sidebar-header';
import MobileSidebar from '@/components/shell/page/mobile-sidebar.vue';
import PageActions from '@/components/shell/page/page-actions.vue';
import PageSkeleton from '@/components/shell/page/page-skeleton.vue';
import PageTitle from '@/components/shell/page/page-title.vue';
import ShellSidebarProvider from '@/components/shell/shell-sidebar-provider.vue';
import PartSuspense from '@/components/suspense.vue';
import { SidebarInset } from '@/components/ui/sidebar';
import { Skeleton } from '@/components/ui/skeleton';
import WhenShown from '@/components/when-shown.vue';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useIsHydrated } from '@/lib/use-hydrated';
import { useKeptList } from '@/lib/use-kept-list';
import { useKeyBindings } from '@/lib/use-key-bindings';
import { useRecentRecordTracking } from '@/lib/use-recent-records';
import { useRouteFocus } from '@/lib/use-route-focus';
import { useScrolledPast } from '@/lib/use-scrolled-past';

// The sidebar stays mounted across visits, and the focus lands on the page's heading after one. Every flex column down
// to the content is `min-w-0`, so a wide table scrolls in its own box rather than widening the page.
const {
    title,
    heading: headingText,
    description,
    breadcrumbs = [],
    actions,
    docksActions = false,
    headerFilters,
    maxContentWidth,
    formWidth,
} = defineProps<{
    title: string;
    heading?: string;
    description?: string | VNode;
    breadcrumbs?: BreadcrumbItem[];
    actions?: VNode;
    docksActions?: boolean;
    headerFilters?: VNode;
    maxContentWidth?: Width | null;
    formWidth?: Width;
}>();

const page = usePage<{ subNavigation?: SubNavigationItem[] }>();
const panel = usePanel();
const t = useTranslator();
const { isDocked } = providePageDock();
const pageTitle = computed(() => `${title} · ${panel.value.brandName}`);
const pageKey = computed(() => `${page.component} ${page.url}`);
const place = computed(() => navigationPlace(panel.value));
const keptList = useKeptList();
const crumbs = computed(() =>
    breadcrumbs.length > 0
        ? breadcrumbs.map((crumb) => (crumb.href ? { ...crumb, href: keptList.value(crumb.href) } : crumb))
        : [{ title }],
);
const tabs = computed(() => page.props.subNavigation);
const width = computed(() => maxContentWidth ?? panel.value.maxContentWidth);

const heading = shallowRef<HTMLElement | null>(null);
// The heading takes the focus of its placeholder if the user left it there.
let isFocused = false;
function setHeading(drawn: unknown) {
    const element = elementOf(drawn as Parameters<typeof elementOf>[0]);
    if (element === heading.value) return;
    if (heading.value && !element) isFocused = heading.value === document.activeElement;
    heading.value = element;
}
// Vue hands over the element before it is in the document, where it takes no focus.
watch(
    heading,
    (element) => {
        if (!element || !isFocused) return;
        isFocused = false;
        element.focus({ preventScroll: true });
    },
    { flush: 'post' },
);
const headingProps = { id: CONTENT_ID, ref: setHeading, tabindex: -1 };
const isHeadingPast = useScrolledPast(heading);
const headingWaits = computed(
    () => renderHooksOn(page).some(needsHeadingProps) && !hasLoadedProp(page, 'renderHookProps'),
);

const palette = reactive({ open: false, loaded: false });
const sheet = reactive({ open: false, loaded: false });
const openPalette = () => Object.assign(palette, { open: true, loaded: true });
const openSheet = () => Object.assign(sheet, { open: true, loaded: true });
useKeyBindings(() => [
    {
        id: 'halogen:command-palette',
        label: t('shortcuts.open_palette'),
        keys: paletteKeys(panel.value),
        isPanel: true,
        run: openPalette,
    },
    { id: 'halogen:shortcuts', label: t('shortcuts.open_sheet'), keys: '?', isPanel: true, run: openSheet },
]);

const slowUrl = ref<string>();
let stopWatching: (() => void) | undefined;
onMounted(() => (stopWatching = watchSlowVisits((url) => (slowUrl.value = url))));
onBeforeUnmount(() => stopWatching?.());
const slowVisit = computed(() => slowUrl.value !== undefined);
useRouteFocus(heading, pageTitle, slowVisit);
useRecentRecordTracking();

// A panel that broadcasts connects once its first page has painted, and its live props refresh from then on.
onMounted(() =>
    watch(
        () => panel.value.broadcasting,
        (broadcasting) => {
            if (broadcasting) void import('@/lib/realtime').then(({ realtime }) => realtime.connect(broadcasting));
        },
        { immediate: true },
    ),
);
// UI SDK's live regions, which `announce` and the toasts write to, exist before the first announcement, as some screen
// readers need.
onMounted(() => prepareAnnouncements(document));

const actionsBefore = useRenderHook('pageHeaderActionsBefore');
const actionsAfter = useRenderHook('pageHeaderActionsAfter');
const hasActions = computed(() => !!actions || actionsBefore.value.length > 0 || actionsAfter.value.length > 0);
const isPhone = useIsBelow('sm');
// The bar has no actions until the header can take them back, or it would hand them over without end.
const isActionsBarShown = computed(
    () =>
        isPhone.value &&
        !headingWaits.value &&
        !isDocked.value &&
        (docksActions || isHeadingPast.value) &&
        hasActions.value,
);
const header = computed(() => ({
    title,
    heading: headingText,
    description,
    breadcrumbs: crumbs.value,
    tabs: tabs.value,
    actions,
    filters: headerFilters,
    place: !isActionsBarShown.value ? ('header' as const) : docksActions ? ('dock' as const) : ('bar' as const),
    resetKey: pageKey.value,
    headingProps,
    hasBreadcrumbs: !!panel.value.withoutTopbar || place.value === 'topbar',
}));

// A page that the server rendered takes no input until the browser has hydrated it, which would lose what the user
// typed, and send a form's fields in the URL. The navigation's links work from the start.
const isHydrated = useIsHydrated();

const widths = computed(() => {
    const { width: open, collapsedWidth: icon } = panel.value.sidebar ?? {};
    return { ...(open && { '--sidebar-width': open }), ...(icon && { '--sidebar-width-icon': icon }) };
});
</script>

<template>
    <SidePanelProvider>
        <ShellSidebarProvider
            data-halogen-layout=""
            :data-halogen-density="panel.density"
            :data-without-topbar="panel.withoutTopbar ? '' : undefined"
            :style="widths"
        >
            <Head :title="pageTitle" />
            <RenderHook hook="headEnd" />
            <!-- Focused directly, so that the URL keeps no hash. -->
            <a
                :href="`#${CONTENT_ID}`"
                class="sr-only focus:not-sr-only focus:fixed focus:start-2 focus:top-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:shadow-md focus:ring-2 focus:ring-ring"
                @click.prevent="heading?.focus()"
            >
                {{ t('layout.skip_to_content') }}
            </a>
            <AppSidebar v-if="place === 'sidebar'" />
            <MobileSidebar v-else-if="place === 'topbar'" />
            <!-- The frame's corners cut the top bar and the action bar, which stick to the window. -->
            <SidebarInset class="sticky-action-bar-frame min-w-0 md:peer-data-[variant=inset]:overflow-clip">
                <AppSidebarHeader
                    v-if="!panel.withoutTopbar"
                    :title="title"
                    :breadcrumbs="crumbs"
                    :tabs="tabs"
                    :place="place"
                    :is-heading-past="isHeadingPast"
                    @search="openPalette"
                />
                <ImpersonationBanner />
                <NetworkStatus />
                <ActionProgress />
                <SidePanelDock>
                    <div
                        :class="
                            cn(
                                '@container mx-auto flex w-full min-w-0 flex-1 flex-col gap-3 px-3 py-4 sm:gap-5 sm:p-6',
                                hasActions && 'max-sm:not-has-[[data-sticky-action-bar]]:pb-20',
                                pageWidth(width, formWidth),
                            )
                        "
                        :aria-busy="slowVisit || undefined"
                        :inert="!isHydrated || undefined"
                    >
                        <PageSkeleton v-if="slowUrl !== undefined" :url="slowUrl" />
                        <div :hidden="slowVisit" class="contents">
                            <RenderHook hook="contentBefore" />
                            <WhenShown v-if="headingWaits" prop="renderHookProps" eager>
                                <PageTitle v-bind="header" />
                                <template #fallback>
                                    <Skeleton v-bind="headingProps" aria-busy="true" class="h-20 w-full" />
                                </template>
                            </WhenShown>
                            <PageTitle v-bind="header" v-else />
                            <ErrorBoundary :reset-key="pageKey">
                                <slot />
                                <template #fallback="{ retry }"><PageFailed @retry="retry" /></template>
                            </ErrorBoundary>
                            <RenderHook hook="contentAfter" />
                        </div>
                    </div>
                </SidePanelDock>
                <PageActionsBar v-if="isActionsBarShown" :is-dock="docksActions">
                    <PageActions :actions="actions" :reset-key="pageKey" />
                </PageActionsBar>
                <PageActionsRegion />
            </SidebarInset>
            <EnvironmentLine />
            <AssistantOwner />
            <PartSuspense v-if="palette.loaded">
                <CommandPalette v-model:open="palette.open" @show-shortcuts="openSheet" />
            </PartSuspense>
            <PartSuspense v-if="sheet.loaded">
                <ShortcutSheet v-model:open="sheet.open" />
            </PartSuspense>
        </ShellSidebarProvider>
        <RenderHook hook="bodyEnd" />
    </SidePanelProvider>
</template>
