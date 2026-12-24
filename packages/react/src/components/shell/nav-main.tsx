import {
    colorClass,
    hasActiveChild,
    isWriting,
    linkCacheTags,
    matches,
    mostUrgentBadge,
    readJson,
    sameJson,
    writeJson,
    yieldToWrites,
    type Icon as IconName,
    type NavigationBadge,
    type NavigationGroup,
    type NavigationItem,
    isPanelUrl,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { ChevronRightIcon, FileTextIcon, LayoutGridIcon } from 'lucide-react';
import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { AliasedIcon, Icon } from '@/components/icon';
import { PanelLink } from '@/components/panel-link';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarMenuSub,
    SidebarMenuSubButton,
    SidebarMenuSubItem,
} from '@/components/ui/sidebar';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useCurrentItemInView } from '@/hooks/use-current-item-in-view';
import { useBrowserState } from '@/hooks/use-hydrated';
import { usePendingPage } from '@/hooks/use-pending-page';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsWriting } from '@/lib/writes';

// As data, which each response lists anew and an item compares, so that it renders only when what it shows changes.
export type NavLink = {
    url: string;
    label: string;
    icon?: IconName;
    isDashboard?: boolean;
    active: boolean;
    childActive: boolean;
    badge?: NavigationBadge;
    newTab?: boolean;
    children: NavLink[];
};

// The badges load after each page, so the navigation keeps the previous page's until they come. They count what a write
// in flight changes, so they load after it.
function useBadges(): Record<string, NavigationBadge> {
    const { url, props } = usePage();
    const loaded = props.navigationBadges;
    const wanted = usePanel().hasNavigationBadges === true;
    const writing = useIsWriting();
    const [last, setLast] = useState(loaded);
    const fetching = useRef(false);
    if (loaded && loaded !== last) setLast(loaded);
    useEffect(() => {
        if (!wanted || loaded || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload(
            yieldToWrites({
                only: ['navigationBadges'],
                preserveErrors: true,
                onFinish: () => (fetching.current = false),
            }),
        );
    }, [wanted, loaded, writing, url]);

    return loaded ?? last ?? {};
}

// `home` is the Dashboard's link, which leads the items without a group unless the panel's home is elsewhere. The item of
// the page that a visit is on its way to is current from the click.
export function useNavLinks() {
    const page = usePage();
    const url = usePendingPage() ?? page.url;
    const { path, navigation, homeUrl } = usePanel();
    const badges = useBadges();
    const t = useTranslator();
    const link = (item: NavigationItem): NavLink => {
        const active = matches(item.activePattern, url);
        return {
            url: item.url,
            label: item.label,
            icon: (active && item.activeIcon) || item.icon,
            active,
            childActive: hasActiveChild(item, url),
            badge: badges[item.url],
            newTab: item.openUrlInNewTab,
            children: (item.children ?? []).map(link),
        };
    };
    // A panel at its host's root has an empty path.
    const root = path || '/';
    const dashboard: NavLink = {
        url: root,
        label: t('pages.dashboard.title'),
        isDashboard: true,
        active: matches(root, url),
        childActive: false,
        children: [],
    };

    return {
        url,
        path,
        link,
        home: homeUrl ? [] : [dashboard],
        ungrouped: (navigation ?? []).filter((group) => !group.label),
        grouped: (navigation ?? []).filter((group) => group.label),
    };
}

export function NavIcon({ link }: { link: NavLink }) {
    if (link.isDashboard) return <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />;
    return link.icon ? <Icon name={link.icon} /> : <FileTextIcon />;
}

const pathOf = (url: string) => url.split('?')[0];

// The browser keeps the open groups by label across visits and reloads (D22).
function useGroupState(path: string): [(group: NavigationGroup) => boolean, (label: string, open: boolean) => void] {
    const key = `halogen:${path}:navigation-groups`;
    const [stored, setStored] = useBrowserState<Record<string, boolean>>(
        () => ({}),
        () => readJson(key) ?? {},
    );
    const isOpen = (group: NavigationGroup) => stored[group.label ?? ''] ?? !group.collapsed;
    const setOpen = useCallback(
        (label: string, open: boolean) =>
            setStored((current) => {
                const next = { ...current, [label]: open };
                writeJson(key, next);
                return next;
            }),
        [key, setStored],
    );
    return [isOpen, setOpen];
}

// Every item shows its own icon, in groups too, so a group's icon stands for it only on the rail, as one menu of its
// items.
export function NavMain() {
    const { url, path, link, home, ungrouped, grouped } = useNavLinks();
    const { collapsed } = useShellSidebar();
    const [isOpen, setOpen] = useGroupState(path);
    const t = useTranslator();
    const here = pathOf(url);
    const nav = useCurrentItemInView(here);
    // The group of the current page shows it, whatever the browser kept, until the user closes the group on that page.
    const [closedOn, setClosedOn] = useState<string | null>(null);
    const changeOpen = useCallback(
        (label: string, open: boolean) => {
            if (!open) setClosedOn(here);
            setOpen(label, open);
        },
        [here, setOpen],
    );
    const current = grouped.find((group) =>
        group.items.some((item) => matches(item.activePattern, here) || hasActiveChild(item, here)),
    );

    return (
        <nav ref={nav} aria-label={t('layout.navigation')} data-halogen-navigation="">
            <SidebarGroup>
                <NavLinks
                    path={path}
                    collapsed={collapsed}
                    links={[...home, ...ungrouped.flatMap((group) => group.items.map(link))]}
                />
            </SidebarGroup>
            {grouped.map((group) =>
                collapsed && group.icon ? (
                    <NavGroupMenu key={group.label} group={group} path={path} links={group.items.map(link)} />
                ) : (
                    <NavGroup
                        key={group.label}
                        group={group}
                        path={path}
                        links={group.items.map(link)}
                        collapsed={collapsed}
                        open={collapsed || isOpen(group) || (group === current && closedOn !== here)}
                        onOpenChange={changeOpen}
                    />
                ),
            )}
        </nav>
    );
}

type GroupProps = { group: NavigationGroup; path: string; links: NavLink[] };

type OpenGroupProps = GroupProps & {
    collapsed: boolean;
    open: boolean;
    onOpenChange: (label: string, open: boolean) => void;
};

function sameGroup(before: GroupProps, after: GroupProps) {
    return before.group === after.group && before.path === after.path && sameJson(before.links, after.links);
}

function sameOpenGroup(before: OpenGroupProps, after: OpenGroupProps) {
    return (
        before.collapsed === after.collapsed &&
        before.open === after.open &&
        before.onOpenChange === after.onOpenChange &&
        sameGroup(before, after)
    );
}

const NavGroup = memo(function NavGroup({ group, path, links, collapsed, open, onOpenChange }: OpenGroupProps) {
    const items = <NavLinks path={path} collapsed={collapsed} links={links} />;
    if (!group.collapsible) {
        return (
            <SidebarGroup data-halogen-navigation-group="" data-halogen-state="expanded">
                <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
                {items}
            </SidebarGroup>
        );
    }

    return (
        <Collapsible
            open={open}
            onOpenChange={(open) => onOpenChange(group.label ?? '', open)}
            render={
                <SidebarGroup data-halogen-navigation-group="" data-halogen-state={open ? 'expanded' : 'collapsed'} />
            }
        >
            <SidebarGroupLabel
                render={<CollapsibleTrigger />}
                className="group/label w-full hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"
            >
                <span>{group.label}</span>
                <AliasedIcon
                    alias="sidebarGroupCollapseButton"
                    fallback={ChevronRightIcon}
                    className="ms-auto transition-transform rtl:rotate-180 group-data-open/label:rotate-90 rtl:group-data-open/label:rotate-90"
                />
            </SidebarGroupLabel>
            <CollapsibleContent>{items}</CollapsibleContent>
        </Collapsible>
    );
}, sameOpenGroup);

const NavGroupMenu = memo(function NavGroupMenu({ group, path, links }: GroupProps) {
    const items = links.flatMap((item) => [item, ...item.children]);
    return (
        <SidebarGroup data-halogen-navigation-group="" data-halogen-state="collapsed">
            <SidebarMenu>
                <SidebarMenuItem>
                    <DropdownMenu>
                        <SidebarMenuButton
                            isActive={items.some((item) => item.active)}
                            className="relative"
                            tooltip={group.label ? { children: group.label, side: 'inline-end' } : undefined}
                            render={<DropdownMenuTrigger />}
                        >
                            {items.some((item) => item.active) && <CurrentMark />}
                            {group.icon && <Icon name={group.icon} />}
                            <span>{group.label}</span>
                        </SidebarMenuButton>
                        <BadgeDot badge={mostUrgentBadge(items.flatMap((item) => (item.badge ? [item.badge] : [])))} />
                        <DropdownMenuContent side="inline-end" align="start" className="min-w-48">
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
                                {items.map((item) => (
                                    <DropdownMenuItem
                                        key={item.url}
                                        data-halogen-navigation-item=""
                                        data-halogen-state={item.active ? 'active' : 'inactive'}
                                        render={linkElement(path, item)}
                                        aria-current={item.active ? 'page' : undefined}
                                    >
                                        <NavIcon link={item} />
                                        <span className="flex-1">{item.label}</span>
                                        {item.badge && <NavBadge badge={item.badge} />}
                                    </DropdownMenuItem>
                                ))}
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarGroup>
    );
}, sameGroup);

export function linkElement(path: string, item: NavLink, describedBy?: string) {
    const props = {
        href: item.url,
        'aria-describedby': describedBy,
        'aria-current': item.active ? ('page' as const) : undefined,
    };
    if (item.newTab) return <a {...props} target="_blank" rel="noopener noreferrer" />;
    return isPanelUrl(item.url, path) ? (
        <PanelLink {...props} prefetch cacheTags={linkCacheTags(path, item.url)} />
    ) : (
        <a {...props} />
    );
}

function NavLinks({ path, collapsed, links }: { path: string; collapsed: boolean; links: NavLink[] }) {
    return (
        <SidebarMenu>
            {links.map((item) => (
                <NavItem key={item.url} path={path} collapsed={collapsed} item={item} />
            ))}
        </SidebarMenu>
    );
}

type ItemProps = { path: string; item: NavLink };

export function sameItem(before: ItemProps, after: ItemProps) {
    return before.path === after.path && sameJson(before.item, after.item);
}

const NavItem = memo(
    function NavItem({ path, collapsed, item }: ItemProps & { collapsed: boolean }) {
        const badge = item.badge && `nav-badge-${item.url}`;
        return (
            <SidebarMenuItem data-halogen-navigation-item="" data-halogen-state={item.active ? 'active' : 'inactive'}>
                <SidebarMenuButton
                    isActive={item.active || (collapsed && item.childActive)}
                    tooltip={collapsed ? { children: item.label, side: 'inline-end' } : undefined}
                    className={cn('relative', badge && 'pe-8')}
                    render={linkElement(path, item, badge)}
                >
                    {(item.active || (collapsed && item.childActive)) && <CurrentMark />}
                    <NavIcon link={item} />
                    <span>{item.label}</span>
                </SidebarMenuButton>
                {item.badge && (
                    <>
                        <SidebarMenuBadge id={badge} className={countTone(item.badge)}>
                            <BadgeLabel badge={item.badge} />
                        </SidebarMenuBadge>
                        <BadgeDot badge={item.badge} />
                    </>
                )}
                {item.children.length > 0 && (
                    <SidebarMenuSub>
                        {item.children.map((child) => (
                            <NavChild key={child.url} path={path} item={child} />
                        ))}
                    </SidebarMenuSub>
                )}
            </SidebarMenuItem>
        );
    },
    (before, after) => before.collapsed === after.collapsed && sameItem(before, after),
);

const NavChild = memo(function NavChild({ path, item }: ItemProps) {
    const badge = item.badge && `nav-badge-${item.url}`;
    return (
        <SidebarMenuSubItem data-halogen-navigation-item="" data-halogen-state={item.active ? 'active' : 'inactive'}>
            <SidebarMenuSubButton
                isActive={item.active}
                className={cn('relative', badge && 'pe-8')}
                render={linkElement(path, item, badge)}
            >
                {item.active && <CurrentMark />}
                <span>{item.label}</span>
            </SidebarMenuSubButton>
            {item.badge && (
                <SidebarMenuBadge id={badge} className={countTone(item.badge)}>
                    <BadgeLabel badge={item.badge} />
                </SidebarMenuBadge>
            )}
        </SidebarMenuSubItem>
    );
}, sameItem);

// The current item shows by more than its fill: a bar in the primary at its start.
function CurrentMark() {
    return <span aria-hidden="true" className="absolute inset-y-2 start-0 w-0.75 rounded-e-full bg-sidebar-primary" />;
}

// A count is plain text. A status colour tints it, and primary, a badge's colour unless set, and gray keep the place's
// own, so that the primary marks only what is current.
function countTone(badge: NavigationBadge, own?: string): string | undefined {
    const { color } = badge;
    return color && color !== 'primary' && color !== 'gray' ? colorClass(color, 'text') : own;
}

// What the count counts is its tooltip, which assistive technology reads with the item.
function BadgeLabel({ badge }: { badge: NavigationBadge }) {
    if (!badge.tooltip) return badge.label;
    return (
        <Tooltip>
            <TooltipTrigger render={<span className="pointer-events-auto" />}>
                {badge.label}
                <span className="sr-only">{badge.tooltip}</span>
            </TooltipTrigger>
            <TooltipContent side="inline-end">{badge.tooltip}</TooltipContent>
        </Tooltip>
    );
}

// A navigation item's count outside the sidebar's own badge: in a menu, the top navigation or a sub-navigation.
export function NavBadge({ badge, id }: { badge: NavigationBadge; id?: string }) {
    return (
        <span id={id} className={cn('text-xs font-medium tabular-nums', countTone(badge, 'text-muted-foreground'))}>
            <BadgeLabel badge={badge} />
        </span>
    );
}

// The rail has no room for the count, so a dot in its tone stands for it. It is the rail's only cue, so it keeps the
// text's shade, which holds 3:1 on the rail where the warning's solid doesn't.
function BadgeDot({ badge }: { badge: NavigationBadge | undefined }) {
    if (!badge) return null;
    return (
        <span
            aria-hidden="true"
            className={cn(
                'pointer-events-none absolute end-1 top-1 hidden size-2 rounded-full bg-current group-data-[collapsible=icon]:block',
                countTone(badge),
            )}
        />
    );
}
