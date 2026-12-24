<script setup lang="ts">
import { localeName, type Action } from '@halogenhq/core';
import { ChevronsUpDownIcon, LogOutIcon } from '@lucide/vue';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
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
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useAppearance, type Appearance } from '@/lib/use-appearance';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import { APPEARANCES, useUserMenu } from '@/lib/use-user-menu';
import LoginLink from './login-link.vue';
import MenuHook from './menu-hook.vue';
import UserAvatar from './user-avatar.vue';
import UserMenuItem from './user-menu-item.vue';

// A guest of a panel with guest access has a "Log in" link in the menu's place.
const { placement } = defineProps<{ placement: 'sidebar' | 'topbar' }>();
const panel = usePanel();
const auth = useAuth();
const { overPage } = useShellSidebar();
const { appearance, updateAppearance } = useAppearance();
const t = useTranslator();
const { modal: UserMenuModal, run, chooseLocale, logOut } = useUserMenu();

const user = computed(() => auth.value.user);
const menu = computed(() =>
    (panel.value.userMenu?.position ?? 'topbar') === placement ? panel.value.userMenu : undefined,
);
const loginUrl = computed(() =>
    (panel.value.withoutTopbar ? 'sidebar' : 'topbar') === placement ? panel.value.loginUrl : undefined,
);
const locales = computed(() => panel.value.locales ?? []);

// The modal outlives the menu, so the focus returns to the menu's trigger.
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
const runAction = (action: Action) => run(action, elementOf(trigger.value));
</script>

<template>
    <LoginLink v-if="!user && loginUrl" :placement="placement" :url="loginUrl" />
    <template v-else-if="user && menu">
        <DropdownMenu>
            <SidebarMenu v-if="placement === 'sidebar'">
                <SidebarMenuItem>
                    <DropdownMenuTrigger>
                        <template #render="{ props, children }">
                            <SidebarMenuButton
                                ref="trigger"
                                size="lg"
                                class="data-open:bg-sidebar-accent"
                                v-bind="props"
                                ><component :is="children"
                            /></SidebarMenuButton>
                        </template>
                        <UserAvatar :user="user" />
                        <div class="grid flex-1 text-start text-sm leading-tight">
                            <span class="truncate font-medium">{{ user.name }}</span>
                            <span v-if="user.email" class="truncate text-xs text-sidebar-foreground/70">{{
                                user.email
                            }}</span>
                        </div>
                        <ChevronsUpDownIcon class="ms-auto size-4" />
                    </DropdownMenuTrigger>
                </SidebarMenuItem>
            </SidebarMenu>
            <DropdownMenuTrigger v-else>
                <!-- On a coarse pointer the button is wider than the avatar, which ends where the page does. -->
                <template #render="{ props, children }">
                    <Button
                        ref="trigger"
                        variant="ghost"
                        size="icon"
                        class="rounded-full pointer-coarse:-me-1.5"
                        v-bind="props"
                        ><component :is="children"
                    /></Button>
                </template>
                <UserAvatar :user="user" />
                <!-- Named as the sidebar's menu is, by the user's name and email address. -->
                <span class="sr-only">{{ user.email ? `${user.name} ${user.email}` : user.name }}</span>
            </DropdownMenuTrigger>
            <!-- WebKit lays an open menu out as an item of the top bar's row of actions, which keeps its width after the
                menu closes, so the topbar's menu renders outside the row. -->
            <DropdownMenuContent
                class="min-w-56"
                :side="placement === 'topbar' || overPage ? 'bottom' : 'inline-end'"
                align="end"
                :container="placement === 'topbar' ? body : undefined"
            >
                <template v-if="placement === 'topbar'">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel class="flex flex-col">
                            <span class="truncate font-medium text-foreground">{{ user.name }}</span>
                            <span v-if="user.email" class="truncate">{{ user.email }}</span>
                        </DropdownMenuLabel>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                </template>
                <MenuHook hook="userMenuItemsBefore" />
                <template v-for="(group, index) in menu.groups ?? []" :key="index">
                    <DropdownMenuGroup>
                        <UserMenuItem
                            v-for="item in group"
                            :key="item.action?.name ?? item.url ?? item.label"
                            :item="item"
                            @run="runAction"
                        />
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                </template>
                <MenuHook hook="userMenuItemsAfter" />
                <template v-if="!panel.withoutThemeSwitcher">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>{{ t('layout.user_menu.appearance') }}</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            :value="appearance"
                            @update:value="(value) => updateAppearance(value as Appearance)"
                        >
                            <DropdownMenuRadioItem
                                v-for="choice in APPEARANCES"
                                :key="choice.value"
                                :value="choice.value"
                            >
                                <AliasedIcon :alias="choice.alias" :fallback="choice.icon" />
                                {{ t(choice.label) }}
                            </DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                </template>
                <template v-if="locales.length > 1">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>{{ t('layout.user_menu.language') }}</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            :value="panel.locale"
                            @update:value="(locale) => chooseLocale(locale as string)"
                        >
                            <DropdownMenuRadioItem
                                v-for="locale in locales"
                                :key="locale"
                                :value="locale"
                                :lang="locale"
                            >
                                {{ localeName(locale) }}
                            </DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                </template>
                <DropdownMenuItem @click="logOut">
                    <AliasedIcon alias="userMenuLogoutButton" :fallback="LogOutIcon" />
                    {{ t('layout.user_menu.logout') }}
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
        <UserMenuModal />
    </template>
</template>
