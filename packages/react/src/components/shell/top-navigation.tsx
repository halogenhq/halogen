import { memo } from 'react';
import { Icon } from '@/components/icon';
import { linkElement, NavBadge, NavIcon, sameItem, useNavLinks, type NavLink } from '@/components/shell/nav-main';
import {
    NavigationMenu,
    NavigationMenuContent,
    NavigationMenuItem,
    NavigationMenuLink,
    NavigationMenuList,
    NavigationMenuTrigger,
    navigationMenuTriggerStyle,
} from '@/components/ui/navigation-menu';
import { useTranslator } from '@/lib/i18n';

export function TopNavigation() {
    const { path, link, home, ungrouped, grouped } = useNavLinks();
    const t = useTranslator();
    const links = [...home, ...ungrouped.flatMap((group) => group.items.map(link))];

    return (
        <NavigationMenu aria-label={t('layout.navigation')} data-halogen-navigation="" className="min-w-0">
            <NavigationMenuList>
                {links
                    .flatMap((item) => [item, ...item.children])
                    .map((item) => (
                        <NavigationMenuItem
                            key={item.url}
                            data-halogen-navigation-item=""
                            data-halogen-state={item.active ? 'active' : 'inactive'}
                        >
                            <TopLink path={path} item={item} className={navigationMenuTriggerStyle()} />
                        </NavigationMenuItem>
                    ))}
                {grouped.map((group) => {
                    const items = group.items.map(link);
                    const current = items.some((item) => item.active || item.childActive);
                    return (
                        <NavigationMenuItem
                            key={group.label}
                            value={group.label ?? undefined}
                            data-halogen-navigation-group=""
                        >
                            <NavigationMenuTrigger data-current={current ? '' : undefined}>
                                {group.icon && <Icon name={group.icon} />}
                                {group.label}
                            </NavigationMenuTrigger>
                            <NavigationMenuContent>
                                <ul className="flex w-64 flex-col gap-0.5">
                                    {items.map((item) => (
                                        <li
                                            key={item.url}
                                            data-halogen-navigation-item=""
                                            data-halogen-state={item.active ? 'active' : 'inactive'}
                                        >
                                            <TopLink path={path} item={item} />
                                            {item.children.length > 0 && (
                                                <ul className="ms-4 flex flex-col gap-0.5 border-s ps-1">
                                                    {item.children.map((child) => (
                                                        <li
                                                            key={child.url}
                                                            data-halogen-navigation-item=""
                                                            data-halogen-state={child.active ? 'active' : 'inactive'}
                                                        >
                                                            <TopLink path={path} item={child} />
                                                        </li>
                                                    ))}
                                                </ul>
                                            )}
                                        </li>
                                    ))}
                                </ul>
                            </NavigationMenuContent>
                        </NavigationMenuItem>
                    );
                })}
            </NavigationMenuList>
        </NavigationMenu>
    );
}

const TopLink = memo(
    function TopLink({ path, item, className }: { path: string; item: NavLink; className?: string }) {
        const badge = item.badge && `top-nav-badge-${item.url}`;
        return (
            <NavigationMenuLink
                current={item.active}
                render={linkElement(path, item, { 'aria-describedby': badge })}
                className={className}
            >
                <NavIcon link={item} />
                <span className="flex-1 truncate">{item.label}</span>
                {item.badge && <NavBadge badge={item.badge} id={badge} />}
            </NavigationMenuLink>
        );
    },
    (before, after) => before.className === after.className && sameItem(before, after),
);
