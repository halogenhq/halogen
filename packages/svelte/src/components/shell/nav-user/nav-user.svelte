<script lang="ts">
    import { localeName, type Appearance, updateAppearance } from '@halogenhq/core';
    import ChevronsUpDownIcon from '@lucide/svelte/icons/chevrons-up-down';
    import LogOutIcon from '@lucide/svelte/icons/log-out';
    import { ActionRunnerModal } from '@/components/actions/action-runner';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { Button } from '@/components/patterns/button';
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
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useAppearance } from '@/lib/use-appearance';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import { APPEARANCES, useUserMenu } from '@/lib/use-user-menu.svelte';
    import LoginLink from './login-link.svelte';
    import MenuHook from './menu-hook.svelte';
    import UserAvatar from './user-avatar.svelte';
    import UserMenuItem from './user-menu-item.svelte';

    // A guest of a panel with guest access has a "Log in" link in the menu's place.
    let { placement }: { placement: 'sidebar' | 'topbar' } = $props();
    const panel = usePanel();
    const auth = useAuth();
    const shell = useShellSidebar();
    const appearance = useAppearance();
    const t = useTranslator();
    const account = useUserMenu();
    let trigger: HTMLElement | null = null;

    const user = $derived(auth.current.user);
    const menu = $derived(panel.current.userMenu);
    const locales = $derived(panel.current.locales ?? []);

    function holdTrigger(element: HTMLElement) {
        trigger = element;
        return () => (trigger = null);
    }
</script>

{#if !user}
    {#if panel.current.loginUrl && placement === (panel.current.withoutTopbar ? 'sidebar' : 'topbar')}
        <LoginLink {placement} url={panel.current.loginUrl} />
    {/if}
{:else if menu && (menu.position ?? 'topbar') === placement}
    <DropdownMenu>
        {#if placement === 'sidebar'}
            <SidebarMenu>
                <SidebarMenuItem>
                    <DropdownMenuTrigger {@attach holdTrigger}>
                        {#snippet render({ props })}
                            <SidebarMenuButton size="lg" {...props} class="data-open:bg-sidebar-accent">
                                <UserAvatar {user} />
                                <div class="grid flex-1 text-start text-sm leading-tight">
                                    <span class="truncate font-medium">{user.name}</span>
                                    {#if user.email}
                                        <span class="truncate text-xs text-sidebar-foreground/70">{user.email}</span>
                                    {/if}
                                </div>
                                <ChevronsUpDownIcon class="ms-auto size-4" />
                            </SidebarMenuButton>
                        {/snippet}
                    </DropdownMenuTrigger>
                </SidebarMenuItem>
            </SidebarMenu>
        {:else}
            <DropdownMenuTrigger {@attach holdTrigger}>
                {#snippet render({ props })}
                    <!-- On a coarse pointer the button is wider than the avatar, which ends where the page does. -->
                    <Button variant="ghost" size="icon" {...props} class="rounded-full pointer-coarse:-me-1.5">
                        <UserAvatar {user} />
                        <!-- Named as the sidebar's menu is, by the user's name and email address. -->
                        <span class="sr-only">{[user.name, user.email].filter(Boolean).join(' ')}</span>
                    </Button>
                {/snippet}
            </DropdownMenuTrigger>
        {/if}
        <!-- WebKit lays an open menu out as an item of the top bar's row of actions, which keeps its width after the menu
        closes, so the topbar's menu renders outside the row. -->
        <DropdownMenuContent
            class="min-w-56"
            side={placement === 'topbar' || shell.overPage ? 'bottom' : 'inline-end'}
            align="end"
            container={placement === 'topbar' ? body : undefined}
        >
            {#if placement === 'topbar'}
                <DropdownMenuGroup>
                    <DropdownMenuLabel class="flex flex-col">
                        <span class="truncate font-medium text-foreground">{user.name}</span>
                        {#if user.email}<span class="truncate">{user.email}</span>{/if}
                    </DropdownMenuLabel>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
            {/if}
            <MenuHook hook="userMenuItemsBefore" />
            {#each menu.groups ?? [] as group, index (index)}
                <DropdownMenuGroup>
                    <!-- The modal outlives the menu, so the focus returns to the menu's trigger. -->
                    {#each group as item (item.action?.name ?? item.url)}
                        <UserMenuItem {item} onRun={(action) => account.run(action, trigger)} />
                    {/each}
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
            {/each}
            <MenuHook hook="userMenuItemsAfter" />
            {#if !panel.current.withoutThemeSwitcher}
                <DropdownMenuGroup>
                    <DropdownMenuLabel>{t('layout.user_menu.appearance')}</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        bind:value={() => appearance.current, (value) => updateAppearance(value as Appearance)}
                    >
                        {#each APPEARANCES as { value, label, alias, icon } (value)}
                            <DropdownMenuRadioItem {value}>
                                <AliasedIcon {alias} fallback={icon} />
                                {t(label)}
                            </DropdownMenuRadioItem>
                        {/each}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
            {/if}
            {#if locales.length > 1}
                <DropdownMenuGroup>
                    <DropdownMenuLabel>{t('layout.user_menu.language')}</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        bind:value={() => panel.current.locale, (locale) => account.chooseLocale(locale as string)}
                    >
                        {#each locales as locale (locale)}
                            <DropdownMenuRadioItem value={locale} lang={locale}>
                                {localeName(locale)}
                            </DropdownMenuRadioItem>
                        {/each}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
            {/if}
            <DropdownMenuItem onclick={() => account.logOut()}>
                <AliasedIcon alias="userMenuLogoutButton" fallback={LogOutIcon} />
                {t('layout.user_menu.logout')}
            </DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
    <ActionRunnerModal runner={account.runner} />
{/if}
