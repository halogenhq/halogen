import { forgetUserStorage, type Action, type IconAlias, type MessageKey } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { MonitorIcon, MoonIcon, SunIcon, type LucideIcon } from '@lucide/vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { usePanel } from '@/lib/panel-context';
import type { Appearance } from '@/lib/use-appearance';

export const APPEARANCES: { value: Appearance; label: MessageKey; alias: IconAlias; icon: LucideIcon }[] = [
    { value: 'light', label: 'layout.user_menu.theme.light', alias: 'themeSwitcherLightButton', icon: SunIcon },
    { value: 'dark', label: 'layout.user_menu.theme.dark', alias: 'themeSwitcherDarkButton', icon: MoonIcon },
    { value: 'system', label: 'layout.user_menu.theme.system', alias: 'themeSwitcherSystemButton', icon: MonitorIcon },
];

// What the user's menu and the command palette do alike.
export function useUserMenu() {
    const panel = usePanel();
    const url = () => `${panel.value.path}/user-menu`;
    const runner = useActionRunner(() => ({ slug: 'user-menu', resourceUrl: url() }));
    return {
        modal: runner.modal,
        run: (action: Action, trigger: HTMLElement | null) =>
            runner.run(action, `${url()}/actions/${encodeURIComponent(action.name)}`, trigger, {
                onSuccess: () => router.flushAll(),
            }),
        // The prefetch cache holds pages in the language the user leaves.
        chooseLocale: (locale: string) =>
            router.put(
                `${panel.value.path}/locale`,
                { locale },
                { preserveScroll: true, onSuccess: () => router.flushAll() },
            ),
        // The prefetch cache holds the previous user's pages, and the browser their lists' searches, layouts and recent
        // records, none of which the next user may see.
        logOut: () =>
            router.post(
                `${panel.value.path}/logout`,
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
