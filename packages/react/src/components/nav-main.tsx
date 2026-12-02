import { Link, usePage } from '@inertiajs/react';
import {
    FileTextIcon,
    FolderIcon,
    LayoutGridIcon,
    type LucideIcon,
    MegaphoneIcon,
    NewspaperIcon,
    ShieldIcon,
    TagIcon,
    UsersIcon,
} from 'lucide-react';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import type { Icon, NavigationItem } from '@/types';

const icons: Partial<Record<Icon, LucideIcon>> = {
    users: UsersIcon,
    'file-text': FileTextIcon,
    folder: FolderIcon,
    megaphone: MegaphoneIcon,
    newspaper: NewspaperIcon,
    shield: ShieldIcon,
    tag: TagIcon,
};

type NavLink = { url: string; label: string; icon: LucideIcon; active: boolean };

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
    const link = (item: NavigationItem): NavLink => ({
        url: item.url,
        label: item.label,
        icon: (item.icon && icons[item.icon]) || FileTextIcon,
        active: matches(item.activePattern, url),
    });
    const dashboard: NavLink = { url: path, label: 'Dashboard', icon: LayoutGridIcon, active: url === path };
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
                            render={<Link href={item.url} prefetch />}
                        >
                            <item.icon />
                            <span>{item.label}</span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                ))}
            </SidebarMenu>
        </SidebarGroup>
    ));
}
