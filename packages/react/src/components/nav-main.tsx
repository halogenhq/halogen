import {
    colorClass,
    hasActiveChild,
    isWriting,
    linkCacheTags,
    matches,
    type NavigationBadge,
    type NavigationGroup,
    type NavigationItem,
} from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/react';
import { ChevronRightIcon, FileTextIcon, LayoutGridIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { AliasedIcon, Icon } from '@/components/icon';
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
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

/** An item of the navigation as it draws on the current page. */
export type NavLink = {
    url: string;
    label: string;
    icon: ReactNode;
    active: boolean;
    /** Whether one of its children is active, which shows on the item where the children don't. */
    childActive: boolean;
    badge?: NavigationBadge;
    newTab?: boolean;
    children: NavLink[];
};

/**
 * The badges of the items, which load after each page, and again as the records they count change in a panel that
 * broadcasts: until they do, the navigation keeps showing those of the page before. They wait for a save in flight,
 * whose flashed toast the two requests would otherwise race for (see `isWriting`).
 */
function useBadges(): Record<string, NavigationBadge> {
    const { url, props } = usePage();
    const loaded = props.navigationBadges;
    const wanted = props.panel.hasNavigationBadges === true;
    const writing = useIsWriting();
    const [last, setLast] = useState(loaded);
    const fetching = useRef(false);
    useEffect(() => {
        if (loaded) setLast(loaded);
    }, [loaded]);
    useEffect(() => {
        if (!wanted || loaded || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload({
            only: ['navigationBadges'],
            preserveErrors: true,
            onFinish: () => (fetching.current = false),
        });
    }, [wanted, loaded, writing, url]);

    return loaded ?? last ?? {};
}

/**
 * The navigation's links on the current page, which the sidebar and the top navigation draw: `link` turns an item
 * into its link, with its active icon while it is active and its children, and `home` is the Dashboard's link, which
 * leads the items without a group unless the panel's home is elsewhere (`homeUrl`).
 */
export function useNavLinks() {
    const { url, props } = usePage();
    const { path, navigation, homeUrl } = props.panel;
    const badges = useBadges();
    const t = useTranslator();
    const link = (item: NavigationItem, withIcon: boolean): NavLink => {
        const active = matches(item.activePattern, url);
        const icon = (active && item.activeIcon) || item.icon;
        return {
            url: item.url,
            label: item.label,
            icon: withIcon ? icon ? <Icon name={icon} /> : <FileTextIcon /> : null,
            active,
            childActive: hasActiveChild(item, url),
            badge: badges[item.url],
            newTab: item.shouldOpenUrlInNewTab,
            children: (item.children ?? []).map((child) => link(child, withIcon)),
        };
    };
    const dashboard: NavLink = {
        url: path,
        label: t('pages.dashboard.title'),
        icon: <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />,
        active: url === path,
        childActive: false,
        children: [],
    };

    return {
        path,
        link,
        home: homeUrl ? [] : [dashboard],
        ungrouped: (navigation ?? []).filter((group) => !group.label),
        grouped: (navigation ?? []).filter((group) => group.label),
    };
}

/**
 * The open groups of the panel at `path`, by label, which the browser keeps across visits and reloads (D22): a group
 * the user hasn't toggled is open unless the server says it starts collapsed.
 */
function useGroupState(path: string): [(group: NavigationGroup) => boolean, (label: string, open: boolean) => void] {
    const key = `halogen:${path}:navigation-groups`;
    const [stored, setStored] = useState<Record<string, boolean>>(() => {
        try {
            return JSON.parse(window.localStorage.getItem(key) ?? '{}') as Record<string, boolean>;
        } catch {
            return {};
        }
    });
    const isOpen = (group: NavigationGroup) => stored[group.label ?? ''] ?? !group.collapsed;
    const setOpen = (label: string, open: boolean) =>
        setStored((current) => {
            const next = { ...current, [label]: open };
            window.localStorage.setItem(key, JSON.stringify(next));
            return next;
        });
    return [isOpen, setOpen];
}

/**
 * The sidebar's links, in a navigation landmark: the dashboard and the items without a group, then each group. A group
 * with an icon shows it beside its heading instead of its items' icons, and, in a sidebar collapsed to its icons, is
 * one menu of its items, as Filament's are. An item's children follow under it, and in a sidebar collapsed to its
 * icons, which has no room for them, the item shows active while one of them is.
 */
export function NavMain() {
    const { path, link, home, ungrouped, grouped } = useNavLinks();
    const { collapsed } = useShellSidebar();
    const [isOpen, setOpen] = useGroupState(path);
    const t = useTranslator();

    return (
        <nav aria-label={t('layout.navigation')} data-halogen-navigation="">
            <SidebarGroup>
                <NavLinks
                    path={path}
                    collapsed={collapsed}
                    links={[...home, ...ungrouped.flatMap((group) => group.items.map((item) => link(item, true)))]}
                />
            </SidebarGroup>
            {grouped.map((group) =>
                collapsed && group.icon ? (
                    <NavGroupMenu
                        key={group.label}
                        group={group}
                        path={path}
                        links={group.items.map((item) => link(item, true))}
                    />
                ) : (
                    <NavGroup
                        key={group.label}
                        group={group}
                        open={collapsed || isOpen(group)}
                        onOpenChange={(open) => setOpen(group.label ?? '', open)}
                    >
                        <NavLinks
                            path={path}
                            collapsed={collapsed}
                            // Collapsed to its icons, each item shows its own.
                            links={group.items.map((item) => link(item, collapsed || !group.icon))}
                        />
                    </NavGroup>
                ),
            )}
        </nav>
    );
}

/** A labelled group, which a collapsible one opens and closes from its label. */
function NavGroup({
    group,
    open,
    onOpenChange,
    children,
}: {
    group: NavigationGroup;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    children: ReactNode;
}) {
    const label = (
        <>
            {group.icon && <Icon name={group.icon} />}
            <span>{group.label}</span>
        </>
    );
    if (!group.collapsible) {
        return (
            <SidebarGroup data-halogen-navigation-group="" data-halogen-state="expanded">
                <SidebarGroupLabel className="gap-2">{label}</SidebarGroupLabel>
                {children}
            </SidebarGroup>
        );
    }

    return (
        <Collapsible
            open={open}
            onOpenChange={onOpenChange}
            render={
                <SidebarGroup data-halogen-navigation-group="" data-halogen-state={open ? 'expanded' : 'collapsed'} />
            }
        >
            <SidebarGroupLabel
                render={<CollapsibleTrigger />}
                className="group/label w-full gap-2 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground pointer-coarse:h-(--nav-item-h)"
            >
                {label}
                <AliasedIcon
                    alias="sidebarGroupCollapseButton"
                    fallback={ChevronRightIcon}
                    className="ms-auto transition-transform rtl:rotate-180 group-data-open/label:rotate-90 rtl:group-data-open/label:rotate-90"
                />
            </SidebarGroupLabel>
            <CollapsibleContent>{children}</CollapsibleContent>
        </Collapsible>
    );
}

/**
 * A group with an icon in a sidebar collapsed to its icons: one button, named by the group, that opens a menu of the
 * group's items, each followed by its children, beside it. It is active when one of its items is, and a dot marks a
 * badge among them.
 */
function NavGroupMenu({ group, path, links }: { group: NavigationGroup; path: string; links: NavLink[] }) {
    const items = links.flatMap((item) => [item, ...item.children]);
    return (
        <SidebarGroup data-halogen-navigation-group="" data-halogen-state="collapsed">
            <SidebarMenu>
                <SidebarMenuItem>
                    <DropdownMenu>
                        <SidebarMenuButton
                            isActive={items.some((item) => item.active)}
                            tooltip={group.label ? { children: group.label, side: 'inline-end' } : undefined}
                            render={<DropdownMenuTrigger />}
                        >
                            {group.icon && <Icon name={group.icon} />}
                            <span>{group.label}</span>
                        </SidebarMenuButton>
                        {items.some((item) => item.badge) && <BadgeDot />}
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
                                        {item.icon}
                                        <span className="flex-1">{item.label}</span>
                                        {item.badge && <Badge badge={item.badge} />}
                                    </DropdownMenuItem>
                                ))}
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarGroup>
    );
}

/**
 * The element of an item's link: an Inertia link into the panel, prefetched, or a plain one to anywhere else, such as
 * another site, and to a new tab when the item says so.
 */
export function linkElement(path: string, item: NavLink, describedBy?: string) {
    const props = {
        href: item.url,
        'aria-describedby': describedBy,
        'aria-current': item.active ? ('page' as const) : undefined,
    };
    if (item.newTab) return <a {...props} target="_blank" rel="noopener noreferrer" />;
    return isPanelUrl(item.url, path) ? (
        <Link {...props} prefetch cacheTags={linkCacheTags(path, item.url)} />
    ) : (
        <a {...props} />
    );
}

/**
 * The links of a group, each with its badge, or a dot for it in a sidebar collapsed to its icons, and its children
 * below it.
 */
function NavLinks({ path, collapsed, links }: { path: string; collapsed: boolean; links: NavLink[] }) {
    return (
        <SidebarMenu>
            {links.map((item) => {
                const badge = item.badge && `nav-badge-${item.url}`;
                return (
                    <SidebarMenuItem
                        key={item.url}
                        data-halogen-navigation-item=""
                        data-halogen-state={item.active ? 'active' : 'inactive'}
                    >
                        <SidebarMenuButton
                            isActive={item.active || (collapsed && item.childActive)}
                            tooltip={collapsed ? { children: item.label, side: 'inline-end' } : undefined}
                            className={badge && 'pe-8'}
                            render={linkElement(path, item, badge)}
                        >
                            {item.icon}
                            <span>{item.label}</span>
                        </SidebarMenuButton>
                        {item.badge && (
                            <>
                                <SidebarMenuBadge id={badge}>
                                    <Badge badge={item.badge} />
                                </SidebarMenuBadge>
                                <BadgeDot />
                            </>
                        )}
                        {item.children.length > 0 && <NavChildren path={path} links={item.children} />}
                    </SidebarMenuItem>
                );
            })}
        </SidebarMenu>
    );
}

/** The children of an item, under it, each with its badge. */
function NavChildren({ path, links }: { path: string; links: NavLink[] }) {
    return (
        <SidebarMenuSub>
            {links.map((item) => {
                const badge = item.badge && `nav-badge-${item.url}`;
                return (
                    <SidebarMenuSubItem
                        key={item.url}
                        data-halogen-navigation-item=""
                        data-halogen-state={item.active ? 'active' : 'inactive'}
                    >
                        <SidebarMenuSubButton
                            isActive={item.active}
                            className={badge && 'pe-8'}
                            render={linkElement(path, item, badge)}
                        >
                            {item.icon}
                            <span>{item.label}</span>
                        </SidebarMenuSubButton>
                        {item.badge && (
                            <SidebarMenuBadge id={badge}>
                                <Badge badge={item.badge} />
                            </SidebarMenuBadge>
                        )}
                    </SidebarMenuSubItem>
                );
            })}
        </SidebarMenuSub>
    );
}

/** An item's badge, with what it counts in a tooltip, which assistive technology reads with the item. */
export function Badge({ badge }: { badge: NavigationBadge }) {
    const label = (
        <span className={`rounded-md px-1.5 ${colorClass(badge.color ?? 'primary', 'subtle')}`}>{badge.label}</span>
    );
    if (!badge.tooltip) return label;
    return (
        <Tooltip>
            <TooltipTrigger render={<span className="pointer-events-auto" />}>
                {label}
                <span className="sr-only">{badge.tooltip}</span>
            </TooltipTrigger>
            <TooltipContent side="inline-end">{badge.tooltip}</TooltipContent>
        </Tooltip>
    );
}

/** The dot that marks a badge in a sidebar collapsed to its icons, where the badge has no room. */
function BadgeDot() {
    return (
        <span
            aria-hidden="true"
            className="pointer-events-none absolute end-1 top-1 hidden size-2 rounded-full bg-primary group-data-[collapsible=icon]:block"
        />
    );
}
