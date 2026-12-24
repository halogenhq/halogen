<script setup lang="ts">
import type { Action, MenuItem, PanelTenant, TenantMenu } from '@halogenhq/core';
import { CreditCardIcon, PlusIcon, SettingsIcon, type LucideIcon } from '@lucide/vue';
import { computed, ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import { RenderHook } from '@/components/render-hook';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { Separator } from '@/components/ui/separator';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import { useTenantMenu } from '@/lib/use-tenant-menu';
import TenantAvatar from './tenant-avatar.vue';
import TenantEntry from './tenant-entry.vue';
import TenantSwitcher from './tenant-switcher.vue';
import TenantTrigger from './tenant-trigger.vue';

const { tenant, menu, placement } = defineProps<{
    tenant: PanelTenant;
    menu: TenantMenu;
    placement: 'sidebar' | 'topbar';
}>();
const t = useTranslator();
const { collapsed } = useShellSidebar();
const { modal: TenantMenuModal, run } = useTenantMenu();
const open = ref(false);

const entries = computed(() => {
    const all: { item: MenuItem; fallback?: LucideIcon }[] = (menu.items ?? []).map((item) => ({ item }));
    if (menu.profile) all.push({ item: menu.profile, fallback: SettingsIcon });
    if (menu.billing) all.push({ item: menu.billing, fallback: CreditCardIcon });
    return all;
});
const keyOf = (item: MenuItem) => item.action?.name ?? item.url ?? item.label;

// The modal outlives the menu, so the focus returns to the menu's trigger.
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
function runAction(action: Action) {
    open.value = false;
    run(action, elementOf(trigger.value));
}
</script>

<template>
    <Popover v-model:open="open">
        <SidebarMenu v-if="placement === 'sidebar'">
            <SidebarMenuItem>
                <PopoverTrigger>
                    <template #render="{ props, children }">
                        <SidebarMenuButton ref="trigger" size="lg" class="data-open:bg-sidebar-accent" v-bind="props"
                            ><component :is="children"
                        /></SidebarMenuButton>
                    </template>
                    <!-- Drawn on the rail alone, so the trigger's text is the tenant's name wherever the name shows. -->
                    <TenantAvatar v-if="collapsed" :name="tenant.name" class="size-8" />
                    <TenantTrigger :tenant="tenant" muted="text-sidebar-foreground/70" />
                </PopoverTrigger>
            </SidebarMenuItem>
        </SidebarMenu>
        <PopoverTrigger v-else>
            <!-- As high as its placeholder, whether or not the tenant has a label line. -->
            <template #render="{ props, children }">
                <Button ref="trigger" variant="ghost" class="h-10" v-bind="props">
                    <component :is="children" />
                </Button>
            </template>
            <TenantTrigger :tenant="tenant" muted="text-muted-foreground" />
        </PopoverTrigger>
        <PopoverContent class="min-w-56 gap-1 p-1" side="bottom" align="start">
            <PopoverTitle class="sr-only">{{ t('tenancy.menu.label') }}</PopoverTitle>
            <RenderHook hook="tenantMenuItemsBefore" />
            <TenantSwitcher v-if="!menu.withoutSwitcher" :current="tenant" :open="open" @visit="open = false" />
            <template v-if="entries.length > 0">
                <Separator v-if="!menu.withoutSwitcher" />
                <ul>
                    <TenantEntry
                        v-for="{ item, fallback } in entries"
                        :key="keyOf(item)"
                        :item="item"
                        :fallback="fallback"
                        @run="runAction"
                        @visit="open = false"
                    />
                </ul>
            </template>
            <RenderHook hook="tenantMenuItemsAfter" />
            <template v-if="menu.registration">
                <Separator v-if="!menu.withoutSwitcher || entries.length > 0" />
                <ul>
                    <TenantEntry
                        :item="menu.registration"
                        :fallback="PlusIcon"
                        @run="runAction"
                        @visit="open = false"
                    />
                </ul>
            </template>
        </PopoverContent>
    </Popover>
    <TenantMenuModal />
</template>
