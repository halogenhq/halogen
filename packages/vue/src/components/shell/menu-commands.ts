import { localeName, type Action, type IconAlias, type MenuItem } from '@halogenhq/core';
import { Building2Icon, LanguagesIcon, LogOutIcon, SettingsIcon, type LucideIcon } from '@lucide/vue';
import { computed, h, type Component, type ComputedRef, type Ref } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import Icon from '@/components/icon.vue';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useAppearance } from '@/lib/use-appearance';
import { useTenantMenu, useTenants } from '@/lib/use-tenant-menu';
import { APPEARANCES, useUserMenu } from '@/lib/use-user-menu';

export type MenuCommand = {
    value: string;
    label: string;
    detail?: string;
    icon: Component;
    isCurrent?: boolean;
    run: () => void;
};

export type MenuCommandGroup = { heading: string; commands: MenuCommand[] };

// `h` can't type a prop that is one of so many names.
const aliased =
    (alias: IconAlias, fallback: LucideIcon): Component =>
    () =>
        h(AliasedIcon as Component, { alias, fallback });

// The user's and the tenant's menus as groups of commands, which the palette finds once the user types: they are a
// click away, so they stay out of its first list. Their actions' modals outlive the palette.
export function useMenuCommands(
    isSearching: Readonly<Ref<boolean>>,
    go: (url: string, newTab?: boolean) => void,
): { groups: ComputedRef<MenuCommandGroup[]>; modals: Component[] } {
    const t = useTranslator();
    const panel = usePanel();
    const auth = useAuth();
    const { appearance, updateAppearance } = useAppearance();
    const account = useUserMenu();
    const place = useTenantMenu();
    const menu = computed(() => panel.value.tenant?.menu);
    const tenants = useTenants(() => isSearching.value && !!menu.value && !menu.value.withoutSwitcher);

    const command = (item: MenuItem, run: (action: Action, trigger: HTMLElement | null) => void): MenuCommand => {
        const { action, icon, url = '' } = item;
        return {
            value: `menu:${action ? `${item.label}:${action.name}` : url}`,
            label: item.label,
            icon: icon ? () => h(Icon, { name: icon }) : SettingsIcon,
            run: () =>
                action ? run(action, document.activeElement as HTMLElement | null) : go(url, item.openUrlInNewTab),
        };
    };

    const tenantGroups = (): MenuCommandGroup[] => {
        const { tenant } = panel.value;
        if (!tenant?.menu) return [];
        const { items = [], profile, billing, registration } = tenant.menu;
        return [
            {
                heading: t('tenancy.menu.switch'),
                commands: (tenants.value ?? []).map(({ name, url }) => ({
                    value: `tenant:${url}`,
                    label: name,
                    icon: Building2Icon,
                    run: () => go(url),
                })),
            },
            {
                heading: tenant.name,
                commands: [...(items ?? []), profile, billing, registration].flatMap((item) =>
                    item ? [command(item, place.run)] : [],
                ),
            },
        ];
    };

    const accountGroups = (): MenuCommandGroup[] => {
        const { userMenu, locales = [], locale: current, withoutThemeSwitcher } = panel.value;
        if (!userMenu) return [];
        const appearances = withoutThemeSwitcher ? [] : APPEARANCES;
        const languages = locales && locales.length > 1 ? locales : [];
        return [
            {
                heading: t('command_palette.account'),
                commands: [
                    ...(userMenu.groups ?? []).flat().map((item) => command(item, account.run)),
                    ...appearances.map(({ value, label, alias, icon }) => ({
                        value: `appearance:${value}`,
                        label: t(label),
                        detail: t('layout.user_menu.appearance'),
                        icon: aliased(alias, icon),
                        isCurrent: value === appearance.value,
                        run: () => updateAppearance(value),
                    })),
                    ...languages.map((locale) => ({
                        value: `locale:${locale}`,
                        label: localeName(locale),
                        detail: t('layout.user_menu.language'),
                        icon: LanguagesIcon,
                        isCurrent: locale === current,
                        run: () => account.chooseLocale(locale),
                    })),
                    {
                        value: 'log-out',
                        label: t('layout.user_menu.logout'),
                        icon: aliased('userMenuLogoutButton', LogOutIcon),
                        run: account.logOut,
                    },
                ],
            },
        ];
    };

    const groups = computed(() =>
        isSearching.value && auth.value.user ? [...tenantGroups(), ...accountGroups()] : [],
    );
    return { groups, modals: [account.modal, place.modal] };
}
