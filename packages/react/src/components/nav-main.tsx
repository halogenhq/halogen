import { Link, usePage } from '@inertiajs/react';
import { FileTextIcon, LayoutGridIcon, type LucideIcon, ShieldIcon, TagIcon, UsersIcon } from 'lucide-react';
import {
    SidebarGroup,
    SidebarGroupLabel,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';

const icons: Record<string, LucideIcon> = {
    users: UsersIcon,
    'file-text': FileTextIcon,
    shield: ShieldIcon,
    tag: TagIcon,
};

export function NavMain() {
    const { url, props } = usePage();
    const { path, navigation } = props.panel;
    const items = [
        { href: path, label: 'Dashboard', icon: LayoutGridIcon, active: url === path },
        ...navigation.map((resource) => ({
            href: `${path}/${resource.slug}`,
            label: resource.navigationLabel,
            icon: icons[resource.navigationIcon ?? ''] ?? FileTextIcon,
            active: url.startsWith(`${path}/${resource.slug}`),
        })),
    ];

    return (
        <SidebarGroup>
            <SidebarGroupLabel>Platform</SidebarGroupLabel>
            <SidebarMenu>
                {items.map((item) => (
                    <SidebarMenuItem key={item.href}>
                        <SidebarMenuButton
                            isActive={item.active}
                            tooltip={item.label}
                            render={<Link href={item.href} prefetch />}
                        >
                            <item.icon />
                            <span>{item.label}</span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                ))}
            </SidebarMenu>
        </SidebarGroup>
    );
}
