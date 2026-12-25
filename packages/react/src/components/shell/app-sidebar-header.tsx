import {
    backCrumb,
    sameJson,
    type BreadcrumbItem as Crumb,
    type NavigationPlace,
    type Panel,
    type SubNavigationItem,
} from '@halogenhq/core';
import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { ArrowLeftIcon, SearchIcon } from 'lucide-react';
import { Fragment, memo } from 'react';
import { Suspense } from '@/components/suspense';
import { SidebarToggle, TenantMenu, TenantMenuPlaceholder } from '@/components/shell/app-sidebar';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { AssistantButton } from '@/components/assistant/assistant-button';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { EnvironmentBadge } from '@/components/environment-indicator';
import { PanelLink } from '@/components/panel-link';
import { NavUser } from '@/components/shell/nav-user';
import { RenderHook } from '@/components/render-hook';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/patterns/button';
import { Kbd } from '@/components/ui/kbd';
import { Separator } from '@/components/ui/separator';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

// Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
const TopNavigation = lazyExport(() => import('@/components/shell/top-navigation'), 'TopNavigation');

type HeaderProps = {
    title: string;
    breadcrumbs: Crumb[];
    tabs: SubNavigationItem[] | undefined;
    place: NavigationPlace;
    isHeadingPast: boolean;
    onSearch: () => void;
};

// A page's layout lists its breadcrumbs anew on each response.
function sameHeader(before: HeaderProps, after: HeaderProps) {
    return (
        before.title === after.title &&
        before.place === after.place &&
        before.isHeadingPast === after.isHeadingPast &&
        before.onSearch === after.onSearch &&
        sameJson(before.breadcrumbs, after.breadcrumbs) &&
        sameJson(before.tabs, after.tabs)
    );
}

// The sticky bar above a page (U9). Below the sidebar's breakpoint, a panel with its navigation in the topbar keeps the
// toggle of the sidebar that opens over the page, which then holds the tenant menu.
export const AppSidebarHeader = memo(function AppSidebarHeader({
    title,
    breadcrumbs,
    tabs,
    place,
    isHeadingPast,
    onSearch,
}: HeaderProps) {
    const panel = usePanel();
    const { overPage, collapsed, hasToggle: toggle } = useShellSidebar();
    const isSidebarHidden = overPage || (collapsed && panel.sidebar?.collapsible === 'offcanvas');

    return (
        <header
            data-halogen-topbar=""
            className="sticky top-0 z-20 flex h-(--header-height) shrink-0 items-center gap-2 border-b bg-background px-4 sm:px-6 pointer-coarse:gap-4"
        >
            <RenderHook hook="topbarStart" />
            {toggle && <SidebarToggle className="-ms-1.5" />}
            {toggle && place !== 'sidebar' && <ToggleDivider />}
            {place !== 'sidebar' && (
                <PanelLink
                    href={panel.homeUrl ?? (panel.path || '/')}
                    prefetch
                    className="me-2 flex shrink-0 items-center gap-2"
                >
                    {panel.brandLogo ? (
                        <BrandLogo panel={panel} className="object-contain object-left" />
                    ) : (
                        <>
                            <BrandMonogram panel={panel} />
                            <span className="truncate font-semibold">{panel.brandName}</span>
                        </>
                    )}
                </PanelLink>
            )}
            {panel.tenant?.menu && place !== 'sidebar' && !(place === 'topbar' && overPage) && (
                <Suspense fallback={<TenantMenuPlaceholder placement="topbar" />}>
                    <TenantMenu placement="topbar" />
                </Suspense>
            )}
            {place === 'topbar' ? (
                !overPage && (
                    <Suspense>
                        <TopNavigation />
                    </Suspense>
                )
            ) : (
                <PageBreadcrumbs
                    title={title}
                    breadcrumbs={breadcrumbs}
                    tabs={tabs}
                    afterToggle={toggle}
                    withTitle={isHeadingPast && isSidebarHidden}
                />
            )}
            {/* On a coarse pointer the gaps keep the hit areas of the bar's 28 px buttons from overlapping. */}
            <div className="ms-auto flex shrink-0 items-center gap-2 pointer-coarse:gap-4 max-md:has-data-[slot=render-hook]:min-w-0 max-md:has-data-[slot=render-hook]:shrink">
                {/* A phone's bar keeps its room for the page's name: the sidebar over the page shows the badge. */}
                <EnvironmentBadge chip="max-sm:hidden" className="max-sm:absolute" />
                <RenderHook hook="globalSearchBefore" />
                <SearchField onOpen={onSearch} />
                <RenderHook hook="globalSearchAfter" />
                <AssistantButton />
                <DatabaseNotificationsTrigger placement="topbar" />
                <NavUser placement="topbar" />
                <RenderHook hook="topbarEnd" />
            </div>
        </header>
    );
}, sameHeader);

// The top bar's search field, a button that looks like one and opens the command palette, so the search is in sight
// and reachable without the keyboard. It shows the hint of the palette's first key binding (`paletteKeys`). Below `md`
// it keeps its icon alone, named by its label.
function SearchField({ onOpen }: { onOpen: () => void }) {
    const t = useTranslator();
    const panel = usePanel();
    const hint = useShortcutHint(paletteKeys(panel).split(' ')[0]);
    const phone = useIsBelow('md');
    return (
        <Button
            variant={phone ? 'ghost' : 'outline'}
            size={phone ? 'icon-sm' : 'default'}
            aria-haspopup="dialog"
            aria-keyshortcuts={hint.ariaKeyshortcuts}
            onClick={onOpen}
            onPointerDown={() => void chunks.commandPalette()}
            onFocus={() => void chunks.commandPalette()}
            className="md:w-56 md:justify-start md:text-muted-foreground"
        >
            <SearchIcon aria-hidden="true" />
            <span className="max-md:sr-only">{t('layout.search')}</span>
            <Kbd aria-hidden="true" className="ms-auto max-md:hidden">
                {hint.text}
            </Kbd>
        </Button>
    );
}

// Each apart by a space, as UI SDK takes them: the global search's key bindings, or ⌘K or Ctrl+K in a panel without
// one.
export function paletteKeys(panel: Pick<Panel, 'globalSearch'>): string {
    return panel.globalSearch?.keyBindings || 'mod+k';
}

// The breadcrumbs' landmark already sets them apart from the toggle, so the line is for the eye alone.
function ToggleDivider({ className }: { className?: string }) {
    return (
        <Separator
            decorative
            orientation="vertical"
            className={cn('me-2 h-4 self-center! pointer-coarse:me-0', className)}
        />
    );
}

// A crumb keeps its own width up to 5rem, its automatic minimum, so a long record's title gives way before the short
// words around it.
const CRUMB = 'w-20 min-w-auto basis-[max-content]';

// A lone crumb that only repeats the page's heading is left out. Below `sm`, a link back to the page above stands for
// them, named by that crumb's title alone, which the arrow reads as back. `withTitle` shows the page's name where no crumb does, for the eye alone, since the
// heading has it, and leaves the link its arrow.
export function PageBreadcrumbs({
    title,
    breadcrumbs,
    tabs,
    afterToggle = false,
    withTitle = false,
}: {
    title: string;
    breadcrumbs: Crumb[];
    tabs?: SubNavigationItem[];
    afterToggle?: boolean;
    withTitle?: boolean;
}) {
    const panel = usePanel();
    const t = useTranslator();
    const crumbs =
        panel.withoutBreadcrumbs || (breadcrumbs.length === 1 && breadcrumbs[0].title === title) ? [] : breadcrumbs;
    const back = backCrumb(crumbs, tabs);
    if (crumbs.length === 0 && !withTitle) return null;

    return (
        <>
            {afterToggle && <ToggleDivider className="max-sm:hidden" />}
            {crumbs.length > 0 && (
                <Breadcrumb
                    data-halogen-breadcrumbs=""
                    aria-label={t('layout.breadcrumbs')}
                    className="hidden min-w-0 flex-1 sm:block"
                >
                    <BreadcrumbList className="flex-nowrap">
                        {crumbs.map((crumb, index) => (
                            <Fragment key={index}>
                                {index > 0 && <BreadcrumbSeparator />}
                                <BreadcrumbItem className={CRUMB}>
                                    {index === crumbs.length - 1 ? (
                                        <BreadcrumbPage className="truncate">{crumb.title}</BreadcrumbPage>
                                    ) : crumb.href ? (
                                        <BreadcrumbLink className="truncate" render={<PanelLink href={crumb.href} />}>
                                            {crumb.title}
                                        </BreadcrumbLink>
                                    ) : (
                                        <span className="truncate">{crumb.title}</span>
                                    )}
                                </BreadcrumbItem>
                            </Fragment>
                        ))}
                    </BreadcrumbList>
                </Breadcrumb>
            )}
            {back?.href && (
                // It gives way to the bar's buttons, which the button's own `shrink-0` wouldn't. A title without room for
                // a word of it wraps out of the button's one line, which leaves the arrow. The cut takes a hit area too, so
                // the button itself is a coarse pointer's target.
                <Button
                    variant="ghost"
                    size="sm"
                    className="min-w-7 shrink-999 flex-wrap content-start justify-start gap-y-0 overflow-hidden px-1.5 sm:hidden pointer-coarse:h-11 pointer-coarse:min-w-11"
                    aria-label={t('layout.back', { title: back.title })}
                    render={<PanelLink href={back.href} />}
                >
                    <span className="flex h-full items-center">
                        <ArrowLeftIcon className="rtl:rotate-180" />
                    </span>
                    {!withTitle && (
                        <span className="flex h-full max-w-max min-w-0 grow basis-12 items-center">
                            <span className="truncate">{back.title}</span>
                        </span>
                    )}
                </Button>
            )}
            {withTitle && (
                <span
                    aria-hidden="true"
                    // A phone's bar has the height for two lines and little width. The room before the title is
                    // already in the arrow's target.
                    className={cn(
                        'min-w-0 flex-1 text-sm font-medium max-sm:line-clamp-2 max-sm:leading-tight sm:truncate',
                        crumbs.length > 0 && 'sm:hidden pointer-coarse:-ms-4',
                    )}
                >
                    {title}
                </span>
            )}
        </>
    );
}
