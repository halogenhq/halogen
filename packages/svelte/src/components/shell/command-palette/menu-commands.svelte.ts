import { localeName, type Icon, type IconAlias, type MenuItem, updateAppearance } from '@halogenhq/core';
import type { LucideIcon } from '@lucide/svelte';
import Building2Icon from '@lucide/svelte/icons/building-2';
import LanguagesIcon from '@lucide/svelte/icons/languages';
import LogOutIcon from '@lucide/svelte/icons/log-out';
import SettingsIcon from '@lucide/svelte/icons/settings';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context.svelte';
import { useAppearance } from '@/lib/use-appearance';
import { useTenantMenu, useTenants } from '@/lib/use-tenant-menu.svelte';
import { APPEARANCES, useUserMenu } from '@/lib/use-user-menu.svelte';

export type MenuCommand = {
    value: string;
    label: string;
    detail?: string;
    // The item's own icon, the one that the panel gives a place, or `fallback`.
    icon: { name?: Icon; alias?: IconAlias; fallback: LucideIcon };
    isCurrent?: boolean;
    run: () => void;
};

type CommandGroup = { heading: string; commands: MenuCommand[] };

// The user's and the tenant's menus as groups of commands, which the palette finds once the user types: they are a
// click away, so they stay out of its first list. The modals of `runners` outlive the palette.
export function useMenuCommands(isSearching: () => boolean, go: (url: string, newTab?: boolean) => void) {
    const t = useTranslator();
    const panel = usePanel();
    const auth = useAuth();
    const appearance = useAppearance();
    const account = useUserMenu();
    const place = useTenantMenu();
    const tenant = $derived(panel.current.tenant);
    const menu = $derived(tenant?.menu);
    const tenants = useTenants(() => isSearching() && !!menu && !menu.withoutSwitcher);

    const command = (item: MenuItem, run: typeof account.run): MenuCommand => {
        const { action, url = '' } = item;
        return {
            value: `menu:${action ? `${item.label}:${action.name}` : url}`,
            label: item.label,
            icon: { name: item.icon, fallback: SettingsIcon },
            run: () =>
                action ? run(action, document.activeElement as HTMLElement | null) : go(url, item.openUrlInNewTab),
        };
    };

    const ofTenant = (): CommandGroup[] => {
        if (!tenant || !menu) return [];
        const items = [...(menu.items ?? []), menu.profile, menu.billing, menu.registration];
        return [
            {
                heading: t('tenancy.menu.switch'),
                commands: (tenants.current ?? []).map(({ name, url }) => ({
                    value: `tenant:${url}`,
                    label: name,
                    icon: { fallback: Building2Icon },
                    run: () => go(url),
                })),
            },
            { heading: tenant.name, commands: items.flatMap((item) => (item ? [command(item, place.run)] : [])) },
        ];
    };

    const ofUser = (): CommandGroup[] => {
        const { userMenu, withoutThemeSwitcher, locales = [], locale: chosen } = panel.current;
        if (!userMenu) return [];
        const items = (userMenu.groups ?? []).flat().map((item) => command(item, account.run));
        const appearances = withoutThemeSwitcher ? [] : APPEARANCES;
        return [
            {
                heading: t('command_palette.account'),
                commands: [
                    ...items,
                    ...appearances.map(({ value, label, alias, icon }) => ({
                        value: `appearance:${value}`,
                        label: t(label),
                        detail: t('layout.user_menu.appearance'),
                        icon: { alias, fallback: icon },
                        isCurrent: value === appearance.current,
                        run: () => updateAppearance(value),
                    })),
                    ...(locales.length > 1 ? locales : []).map((locale) => ({
                        value: `locale:${locale}`,
                        label: localeName(locale),
                        detail: t('layout.user_menu.language'),
                        icon: { fallback: LanguagesIcon },
                        isCurrent: locale === chosen,
                        run: () => account.chooseLocale(locale),
                    })),
                    {
                        value: 'log-out',
                        label: t('layout.user_menu.logout'),
                        icon: { alias: 'userMenuLogoutButton' as const, fallback: LogOutIcon },
                        run: account.logOut,
                    },
                ],
            },
        ];
    };

    const groups = $derived(isSearching() && auth.current.user ? [...ofTenant(), ...ofUser()] : []);
    return {
        get groups() {
            return groups;
        },
        runners: [account.runner, place.runner],
    };
}
