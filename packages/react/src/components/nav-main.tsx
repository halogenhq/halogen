import { Link, router, usePage } from '@inertiajs/react';
import { ChevronRightIcon, FileTextIcon, LayoutGridIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { badgeColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { linkCacheTags } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import { isWriting, useIsWriting } from '@/lib/writes';
import type { NavigationBadge, NavigationGroup, NavigationItem } from '@/types';

type NavLink = { url: string; label: string; icon: ReactNode; active: boolean; badge?: NavigationBadge };

/** Whether `url` matches an item's `activePattern`, in which `*` matches any run of characters. */
export function matches(pattern: string, url: string): boolean {
    const source = pattern
        .split('*')
        .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
        .join('.*');

    return new RegExp(`^${source}$`).test(url);
}

/**
 * The badges of the items, which load after each page: until they do, the sidebar keeps showing those of the page
 * before. They wait for a save in flight, whose flashed toast the two requests would otherwise race for (see
 * `lib/writes`).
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

export function NavMain() {
    const { url, props } = usePage();
    const { path, navigation } = props.panel;
    const badges = useBadges();
    const t = useTranslator();
    const link = (item: NavigationItem): NavLink => ({
        url: item.url,
        label: item.label,
        icon: item.icon ? <Icon name={item.icon} /> : <FileTextIcon />,
        active: matches(item.activePattern, url),
        badge: badges[item.url],
    });
    const dashboard: NavLink = {
        url: path,
        label: t('pages.dashboard.title'),
        icon: <LayoutGridIcon />,
        active: url === path,
    };
    // The Dashboard leads the unlabelled group, which holds the items without a group.
    const [ungrouped, grouped] = [
        navigation.filter((group) => !group.label),
        navigation.filter((group) => group.label),
    ];

    return (
        <>
            <SidebarGroup>
                <NavLinks path={path} links={[dashboard, ...ungrouped.flatMap((group) => group.items.map(link))]} />
            </SidebarGroup>
            {grouped.map((group) => (
                <NavGroup key={group.label} group={group}>
                    <NavLinks path={path} links={group.items.map(link)} />
                </NavGroup>
            ))}
        </>
    );
}

/** A labelled group, which a collapsible one opens and closes from its label. */
function NavGroup({ group, children }: { group: NavigationGroup; children: ReactNode }) {
    const label = (
        <>
            {group.icon && <Icon name={group.icon} />}
            <span>{group.label}</span>
        </>
    );
    if (!group.collapsible) {
        return (
            <SidebarGroup>
                <SidebarGroupLabel className="gap-2">{label}</SidebarGroupLabel>
                {children}
            </SidebarGroup>
        );
    }

    return (
        <Collapsible defaultOpen render={<SidebarGroup />}>
            <SidebarGroupLabel
                render={<CollapsibleTrigger />}
                className="group/label w-full gap-2 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"
            >
                {label}
                <ChevronRightIcon className="ml-auto transition-transform group-data-panel-open/label:rotate-90" />
            </SidebarGroupLabel>
            <CollapsibleContent>{children}</CollapsibleContent>
        </Collapsible>
    );
}

/** The links of a group. One into the panel is an Inertia link, prefetched; any other, such as to another site, isn't. */
function NavLinks({ path, links }: { path: string; links: NavLink[] }) {
    return (
        <SidebarMenu>
            {links.map((item) => {
                const badge = item.badge && `nav-badge-${item.url}`;
                const inPanel = item.url === path || item.url.startsWith(`${path}/`);
                const props = { href: item.url, 'aria-describedby': badge };
                return (
                    <SidebarMenuItem key={item.url}>
                        <SidebarMenuButton
                            isActive={item.active}
                            tooltip={item.label}
                            className={badge && 'pr-8'}
                            render={
                                inPanel ? (
                                    <Link {...props} prefetch cacheTags={linkCacheTags(path, item.url)} />
                                ) : (
                                    <a {...props} />
                                )
                            }
                        >
                            {item.icon}
                            <span>{item.label}</span>
                        </SidebarMenuButton>
                        {item.badge && (
                            <SidebarMenuBadge id={badge}>
                                <span className={`rounded-md px-1.5 ${badgeColor(item.badge.color ?? 'primary')}`}>
                                    {item.badge.label}
                                </span>
                            </SidebarMenuBadge>
                        )}
                    </SidebarMenuItem>
                );
            })}
        </SidebarMenu>
    );
}
