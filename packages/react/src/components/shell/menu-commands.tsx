import { localeName, type MenuItem } from '@halogenhq/core';
import { Building2Icon, LanguagesIcon, LogOutIcon, SettingsIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { AliasedIcon, Icon } from '@/components/icon';
import { useAppearance } from '@/hooks/use-appearance';
import { useTenantMenu, useTenants } from '@/hooks/use-tenant-menu';
import { APPEARANCES, useUserMenu } from '@/hooks/use-user-menu';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

export type MenuCommand = {
    value: string;
    label: string;
    detail?: string;
    icon: ReactNode;
    isCurrent?: boolean;
    run: () => void;
};

type CommandGroup = { heading: string; commands: MenuCommand[] };

// The user's and the tenant's menus as groups of commands, which the palette finds once the user types: they are a
// click away, so they stay out of its first list. Their actions' modals outlive the palette.
export function useMenuCommands(
    isSearching: boolean,
    go: (url: string, newTab?: boolean) => void,
): { groups: CommandGroup[]; modals: ReactNode } {
    const t = useTranslator();
    const panel = usePanel();
    const { user } = useAuth();
    const { appearance, updateAppearance } = useAppearance();
    const { tenant, userMenu, locales = [] } = panel;
    const account = useUserMenu();
    const place = useTenantMenu(tenant);
    const menu = tenant?.menu;
    const tenants = useTenants(isSearching && !!menu && !menu.withoutSwitcher);
    const modals = (
        <>
            {account.modal}
            {place.modal}
        </>
    );
    if (!isSearching || !user) return { groups: [], modals };

    const command = (item: MenuItem, run: typeof account.run): MenuCommand => {
        const { action, url = '' } = item;
        return {
            value: `menu:${action ? `${item.label}:${action.name}` : url}`,
            label: item.label,
            icon: item.icon ? <Icon name={item.icon} /> : <SettingsIcon />,
            run: () =>
                action ? run(action, document.activeElement as HTMLElement | null) : go(url, item.openUrlInNewTab),
        };
    };
    const groups: CommandGroup[] = [];
    if (menu) {
        const items = [...(menu.items ?? []), menu.profile, menu.billing, menu.registration];
        groups.push(
            {
                heading: t('tenancy.menu.switch'),
                commands: (tenants ?? []).map(({ name, url }) => ({
                    value: `tenant:${url}`,
                    label: name,
                    icon: <Building2Icon />,
                    run: () => go(url),
                })),
            },
            {
                heading: tenant.name,
                commands: items.flatMap((item) => (item ? [command(item, place.run)] : [])),
            },
        );
    }
    if (userMenu) {
        groups.push({
            heading: t('command_palette.account'),
            commands: [
                ...(userMenu.groups ?? []).flat().map((item) => command(item, account.run)),
                ...(panel.withoutThemeSwitcher ? [] : APPEARANCES).map(({ value, label, alias, icon }) => ({
                    value: `appearance:${value}`,
                    label: t(label),
                    detail: t('layout.user_menu.appearance'),
                    icon: <AliasedIcon alias={alias} fallback={icon} />,
                    isCurrent: value === appearance,
                    run: () => updateAppearance(value),
                })),
                ...(locales.length > 1 ? locales : []).map((locale) => ({
                    value: `locale:${locale}`,
                    label: localeName(locale),
                    detail: t('layout.user_menu.language'),
                    icon: <LanguagesIcon />,
                    isCurrent: locale === panel.locale,
                    run: () => account.chooseLocale(locale),
                })),
                {
                    value: 'log-out',
                    label: t('layout.user_menu.logout'),
                    icon: <AliasedIcon alias="userMenuLogoutButton" fallback={LogOutIcon} />,
                    run: account.logOut,
                },
            ],
        });
    }
    return { groups, modals };
}
