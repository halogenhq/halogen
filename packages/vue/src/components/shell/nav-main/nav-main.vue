<script setup lang="ts">
import { hasActiveChild, matches, readJson, writeJson, type NavigationGroup } from '@halogenhq/core';
import { computed, ref, useTemplateRef } from 'vue';
import { SidebarGroup } from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useCurrentItemInView } from '@/lib/use-current-item-in-view';
import { useBrowserState } from '@/lib/use-hydrated';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import NavGroupMenu from './nav-group-menu.vue';
import NavGroup from './nav-group.vue';
import NavLinks from './nav-links.vue';
import { useNavLinks } from './use-nav-links';

// Every item shows its own icon, in groups too, so a group's icon stands for it only on the rail, as one menu of its
// items.
const { url, links } = useNavLinks();
const { collapsed } = useShellSidebar();
const panel = usePanel();
const t = useTranslator();
const nav = useTemplateRef('nav');
const here = computed(() => url.value.split('?')[0]);
useCurrentItemInView(nav, here);

// The browser keeps the open groups by label across visits and reloads (D22).
const key = () => `halogen:${panel.value.path}:navigation-groups`;
const stored = useBrowserState<Record<string, boolean>>(
    () => ({}),
    () => readJson(key()) ?? {},
);
// The group of the current page shows it, whatever the browser kept, until the user closes the group on that page.
const closedOn = ref<string>();
const current = computed(
    () =>
        links.value.grouped.find(({ group }) =>
            group.items.some((item) => matches(item.activePattern, here.value) || hasActiveChild(item, here.value)),
        )?.group,
);

const isOpen = (group: NavigationGroup) =>
    collapsed.value ||
    (stored.value[group.label ?? ''] ?? !group.collapsed) ||
    (group === current.value && closedOn.value !== here.value);

function setOpen(group: NavigationGroup, open: boolean) {
    if (!open) closedOn.value = here.value;
    stored.value = { ...stored.value, [group.label ?? '']: open };
    writeJson(key(), stored.value);
}
</script>

<template>
    <nav ref="nav" :aria-label="t('layout.navigation')" data-halogen-navigation="">
        <SidebarGroup><NavLinks :collapsed="collapsed" :links="links.ungrouped" /></SidebarGroup>
        <template v-for="{ group, links: items } in links.grouped" :key="group.label">
            <NavGroupMenu v-if="collapsed && group.icon" :group="group" :links="items" />
            <NavGroup
                v-else
                :group="group"
                :links="items"
                :collapsed="collapsed"
                :open="isOpen(group)"
                @update:open="(open) => setOpen(group, open)"
            />
        </template>
    </nav>
</template>
