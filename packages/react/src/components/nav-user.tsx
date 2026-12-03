import { Link, router, usePage } from '@inertiajs/react';
import { ChevronsUpDownIcon, LogOutIcon, MonitorIcon, MoonIcon, SunIcon } from 'lucide-react';
import { Icon } from '@/components/icon';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from '@/components/ui/sidebar';
import { useAppearance, type Appearance } from '@/hooks/use-appearance';
import { useInitials } from '@/hooks/use-initials';
import { useTranslator } from '@/lib/i18n';

export function NavUser() {
    const { panel, auth } = usePage().props;
    const { isMobile } = useSidebar();
    const { appearance, updateAppearance } = useAppearance();
    const initials = useInitials();
    const t = useTranslator();
    if (!auth.user) return null;
    const { name, email, avatarUrl } = auth.user;
    const items = panel.userMenuItems ?? [];

    return (
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={<SidebarMenuButton size="lg" className="data-popup-open:bg-sidebar-accent" />}
                    >
                        <Avatar className="size-8 rounded-lg">
                            {avatarUrl && <AvatarImage src={avatarUrl} alt="" className="rounded-lg" />}
                            <AvatarFallback className="rounded-lg text-foreground">{initials(name)}</AvatarFallback>
                        </Avatar>
                        <div className="grid flex-1 text-left text-sm leading-tight">
                            <span className="truncate font-medium">{name}</span>
                            {email && <span className="truncate text-xs text-muted-foreground">{email}</span>}
                        </div>
                        <ChevronsUpDownIcon className="ml-auto size-4" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent className="min-w-56" side={isMobile ? 'bottom' : 'right'} align="end">
                        {items.length > 0 && (
                            <>
                                <DropdownMenuGroup>
                                    {items.map((item) => (
                                        <DropdownMenuItem
                                            key={item.url}
                                            render={
                                                item.url === panel.path || item.url.startsWith(`${panel.path}/`) ? (
                                                    <Link href={item.url} />
                                                ) : (
                                                    <a href={item.url} />
                                                )
                                            }
                                        >
                                            {item.icon && <Icon name={item.icon} />}
                                            {item.label}
                                        </DropdownMenuItem>
                                    ))}
                                </DropdownMenuGroup>
                                <DropdownMenuSeparator />
                            </>
                        )}
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>{t('layout.user_menu.appearance')}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup
                                value={appearance}
                                onValueChange={(value) => updateAppearance(value as Appearance)}
                            >
                                <DropdownMenuRadioItem value="light">
                                    <SunIcon />
                                    {t('layout.user_menu.theme.light')}
                                </DropdownMenuRadioItem>
                                <DropdownMenuRadioItem value="dark">
                                    <MoonIcon />
                                    {t('layout.user_menu.theme.dark')}
                                </DropdownMenuRadioItem>
                                <DropdownMenuRadioItem value="system">
                                    <MonitorIcon />
                                    {t('layout.user_menu.theme.system')}
                                </DropdownMenuRadioItem>
                            </DropdownMenuRadioGroup>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem
                            onClick={() =>
                                // The prefetch cache holds the previous user's pages, which the next user must not see.
                                router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() })
                            }
                        >
                            <LogOutIcon />
                            {t('layout.user_menu.logout')}
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    );
}
