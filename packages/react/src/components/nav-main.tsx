import { Link, usePage } from '@inertiajs/react';
import { FileTextIcon, LayoutGridIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Icon } from '@/components/icon';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { linkCacheTags } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import type { NavigationItem } from '@/types';

type NavLink = { url: string; label: string; icon: ReactNode; active: boolean };

/** Whether `url` matches an item's `activePattern`, in which `*` matches any run of characters. */
function matches(pattern: string, url: string): boolean {
    const source = pattern
        .split('*')
        .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
        .join('.*');

    return new RegExp(`^${source}$`).test(url);
}

export function NavMain() {
    const { url, props } = usePage();
    const { path, navigation } = props.panel;
    const t = useTranslator();
    const link = (item: NavigationItem): NavLink => ({
        url: item.url,
        label: item.label,
        icon: item.icon ? <Icon name={item.icon} /> : <FileTextIcon />,
        active: matches(item.activePattern, url),
    });
    const dashboard: NavLink = {
        url: path,
        label: t('pages.dashboard.title'),
        icon: <LayoutGridIcon />,
        active: url === path,
    };
    // The Dashboard leads the unlabelled group, which holds the items without a group.
    const groups = [
        {
            label: null,
            links: [dashboard, ...navigation.filter((group) => !group.label).flatMap((group) => group.items.map(link))],
        },
        ...navigation
            .filter((group) => group.label)
            .map((group) => ({ label: group.label, links: group.items.map(link) })),
    ];

    return groups.map((group) => (
        <SidebarGroup key={group.label ?? ''}>
            {group.label && <SidebarGroupLabel>{group.label}</SidebarGroupLabel>}
            <SidebarMenu>
                {group.links.map((item) => (
                    <SidebarMenuItem key={item.url}>
                        <SidebarMenuButton
                            isActive={item.active}
                            tooltip={item.label}
                            render={<Link href={item.url} prefetch cacheTags={linkCacheTags(path, item.url)} />}
                        >
                            {item.icon}
                            <span>{item.label}</span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                ))}
            </SidebarMenu>
        </SidebarGroup>
    ));
}
