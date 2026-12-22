import { forgetUserStorage, type Action, type IconAlias, type MessageKey } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { MonitorIcon, MoonIcon, SunIcon, type LucideIcon } from 'lucide-react';
import { useActionRunner } from '@/components/actions/action-runner';
import type { Appearance } from '@/hooks/use-appearance';
import { usePanel } from '@/lib/panel-context';

export const APPEARANCES: { value: Appearance; label: MessageKey; alias: IconAlias; icon: LucideIcon }[] = [
    { value: 'light', label: 'layout.user_menu.theme.light', alias: 'themeSwitcherLightButton', icon: SunIcon },
    { value: 'dark', label: 'layout.user_menu.theme.dark', alias: 'themeSwitcherDarkButton', icon: MoonIcon },
    { value: 'system', label: 'layout.user_menu.theme.system', alias: 'themeSwitcherSystemButton', icon: MonitorIcon },
];

// What the user's menu and the command palette do alike.
export function useUserMenu() {
    const { path } = usePanel();
    const runner = useActionRunner({ slug: 'user-menu', resourceUrl: `${path}/user-menu` });
    return {
        modal: runner.modal,
        run: (action: Action, trigger: HTMLElement | null) =>
            runner.run(action, `${path}/user-menu/actions/${encodeURIComponent(action.name)}`, trigger, {
                onSuccess: () => router.flushAll(),
            }),
        // The prefetch cache holds pages in the language the user leaves.
        chooseLocale: (locale: string) =>
            router.put(`${path}/locale`, { locale }, { preserveScroll: true, onSuccess: () => router.flushAll() }),
        // The prefetch cache holds the previous user's pages, and the browser their lists' searches, layouts and recent
        // records, none of which the next user may see.
        logOut: () =>
            router.post(
                `${path}/logout`,
                {},
                {
                    onSuccess: () => {
                        router.flushAll();
                        forgetUserStorage();
                    },
                },
            ),
    };
}
