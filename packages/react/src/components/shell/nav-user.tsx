import {
    colorClass,
    forgetUserStorage,
    localeName,
    type MenuItem,
    type PanelUser,
    isPanelUrl,
    initials,
} from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { ChevronsUpDownIcon, LogInIcon, LogOutIcon, MonitorIcon, MoonIcon, SunIcon } from 'lucide-react';
import { Fragment, memo, useRef } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { AliasedIcon, Icon } from '@/components/icon';
import { RenderHook, useRenderHook } from '@/components/render-hook';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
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
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { useAppearance, type Appearance } from '@/hooks/use-appearance';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// A guest of a panel with guest access has a "Log in" link in the menu's place.
export const NavUser = memo(function NavUser({ placement }: { placement: 'sidebar' | 'topbar' }) {
    const panel = usePanel();
    const auth = useAuth();
    const { overPage } = useShellSidebar();
    const { appearance, updateAppearance } = useAppearance();
    const t = useTranslator();
    const trigger = useRef<HTMLButtonElement>(null);
    const runner = useActionRunner({ slug: 'user-menu', resourceUrl: `${panel.path}/user-menu` });
    const menu = panel.userMenu;
    if (!auth.user) {
        const place = panel.withoutTopbar ? 'sidebar' : 'topbar';
        return panel.loginUrl && place === placement ? <LoginLink placement={placement} url={panel.loginUrl} /> : null;
    }
    if (!menu || (menu.position ?? 'topbar') !== placement) return null;
    const groups = menu.groups ?? [];

    const item = (item: MenuItem) => {
        const destructive = item.color === 'danger';
        const props = {
            variant: destructive ? ('destructive' as const) : undefined,
            className: item.color && !destructive ? colorClass(item.color, 'text') : undefined,
        };
        const content = (
            <>
                {item.icon && <Icon name={item.icon} />}
                {item.label}
            </>
        );
        if (item.action) {
            const action = item.action;
            const url = `${panel.path}/user-menu/actions/${encodeURIComponent(action.name)}`;
            return (
                <DropdownMenuItem
                    key={action.name}
                    {...props}
                    // The modal outlives the menu, so the focus returns to the menu's trigger.
                    onClick={() => runner.run(action, url, trigger.current, { onSuccess: () => router.flushAll() })}
                >
                    {content}
                </DropdownMenuItem>
            );
        }
        const url = item.url ?? '';
        const render = item.openUrlInNewTab ? (
            <a href={url} target="_blank" rel="noopener noreferrer" />
        ) : isPanelUrl(url, panel.path) ? (
            <Link href={url} />
        ) : (
            <a href={url} />
        );
        return (
            <DropdownMenuItem key={url} {...props} render={render}>
                {content}
            </DropdownMenuItem>
        );
    };

    return (
        <>
            <DropdownMenu>
                {placement === 'sidebar' ? (
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <DropdownMenuTrigger
                                ref={trigger}
                                render={<SidebarMenuButton size="lg" className="data-open:bg-sidebar-accent" />}
                            >
                                <UserAvatar user={auth.user} fallbackClassName="bg-sidebar-accent" />
                                <div className="grid flex-1 text-start text-sm leading-tight">
                                    <span className="truncate font-medium">{auth.user.name}</span>
                                    {auth.user.email && (
                                        <span className="truncate text-xs text-muted-foreground">
                                            {auth.user.email}
                                        </span>
                                    )}
                                </div>
                                <ChevronsUpDownIcon className="ms-auto size-4" />
                            </DropdownMenuTrigger>
                        </SidebarMenuItem>
                    </SidebarMenu>
                ) : (
                    <DropdownMenuTrigger
                        ref={trigger}
                        render={<Button variant="ghost" size="icon" className="rounded-full" />}
                    >
                        <UserAvatar user={auth.user} />
                        {/* Named as the sidebar's menu is, by the user's name and email address. */}
                        <span className="sr-only">
                            {auth.user.name}
                            {auth.user.email && ` ${auth.user.email}`}
                        </span>
                    </DropdownMenuTrigger>
                )}
                <DropdownMenuContent
                    className="min-w-56"
                    side={placement === 'topbar' || overPage ? 'bottom' : 'inline-end'}
                    align="end"
                    // WebKit lays an open menu out as an item of the top bar's row of actions, which keeps its width
                    // after the menu closes, so the topbar's menu renders outside the row.
                    container={placement === 'topbar' ? body : undefined}
                >
                    {placement === 'topbar' && (
                        <>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel className="flex flex-col">
                                    <span className="truncate font-medium text-foreground">{auth.user.name}</span>
                                    {auth.user.email && <span className="truncate">{auth.user.email}</span>}
                                </DropdownMenuLabel>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                        </>
                    )}
                    <MenuHook hook="userMenuItemsBefore" />
                    {groups.map((group, index) => (
                        <Fragment key={index}>
                            <DropdownMenuGroup>{group.map(item)}</DropdownMenuGroup>
                            <DropdownMenuSeparator />
                        </Fragment>
                    ))}
                    <MenuHook hook="userMenuItemsAfter" />
                    {!panel.withoutThemeSwitcher && (
                        <>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>{t('layout.user_menu.appearance')}</DropdownMenuLabel>
                                <DropdownMenuRadioGroup
                                    value={appearance}
                                    onValueChange={(value) => updateAppearance(value as Appearance)}
                                >
                                    <DropdownMenuRadioItem value="light">
                                        <AliasedIcon alias="themeSwitcherLightButton" fallback={SunIcon} />
                                        {t('layout.user_menu.theme.light')}
                                    </DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="dark">
                                        <AliasedIcon alias="themeSwitcherDarkButton" fallback={MoonIcon} />
                                        {t('layout.user_menu.theme.dark')}
                                    </DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="system">
                                        <AliasedIcon alias="themeSwitcherSystemButton" fallback={MonitorIcon} />
                                        {t('layout.user_menu.theme.system')}
                                    </DropdownMenuRadioItem>
                                </DropdownMenuRadioGroup>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                        </>
                    )}
                    {panel.locales && panel.locales.length > 1 && (
                        <>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>{t('layout.user_menu.language')}</DropdownMenuLabel>
                                <DropdownMenuRadioGroup
                                    value={panel.locale}
                                    onValueChange={(locale) =>
                                        // The prefetch cache holds pages in the language the user leaves.
                                        router.put(
                                            `${panel.path}/locale`,
                                            { locale: locale as string },
                                            { preserveScroll: true, onSuccess: () => router.flushAll() },
                                        )
                                    }
                                >
                                    {panel.locales.map((locale) => (
                                        <DropdownMenuRadioItem key={locale} value={locale} lang={locale}>
                                            {localeName(locale)}
                                        </DropdownMenuRadioItem>
                                    ))}
                                </DropdownMenuRadioGroup>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                        </>
                    )}
                    <DropdownMenuItem
                        onClick={() =>
                            // The prefetch cache holds the previous user's pages, and the browser their lists'
                            // searches, layouts and recent records, none of which the next user may see.
                            router.post(
                                `${panel.path}/logout`,
                                {},
                                {
                                    onSuccess: () => {
                                        router.flushAll();
                                        forgetUserStorage();
                                    },
                                },
                            )
                        }
                    >
                        <AliasedIcon alias="userMenuLogoutButton" fallback={LogOutIcon} />
                        {t('layout.user_menu.logout')}
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            {runner.modal}
        </>
    );
});

function LoginLink({ placement, url }: { placement: 'sidebar' | 'topbar'; url: string }) {
    const t = useTranslator();
    const content = (
        <>
            <LogInIcon aria-hidden="true" />
            <span>{t('layout.user_menu.login')}</span>
        </>
    );
    if (placement === 'sidebar') {
        return (
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarMenuButton render={<Link href={url} />}>{content}</SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        );
    }
    return (
        <Button variant="ghost" size="sm" render={<Link href={url} />}>
            {content}
        </Button>
    );
}

// The sidebar sits on the muted tone, so its avatar takes the sidebar's next step.
function UserAvatar({ user, fallbackClassName }: { user: PanelUser; fallbackClassName?: string }) {
    return (
        <Avatar aria-hidden="true">
            {user.avatarUrl && <AvatarImage src={user.avatarUrl} alt="" />}
            {/* Decorative, as the image is: the user's name follows it. */}
            <AvatarFallback aria-hidden="true" className={fallbackClassName}>
                {initials(user.name)}
            </AvatarFallback>
        </Avatar>
    );
}

function MenuHook({ hook }: { hook: 'userMenuItemsBefore' | 'userMenuItemsAfter' }) {
    if (useRenderHook(hook).length === 0) return null;
    return (
        <>
            <DropdownMenuGroup>
                <RenderHook hook={hook} />
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
        </>
    );
}
