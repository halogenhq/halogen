<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { Sheet, SheetClose, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { Sidebar, SidebarRail } from '@/components/ui/sidebar';
import { useDirection, useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useCloseOnVisit } from '@/lib/use-close-on-visit';
import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom';
import { useShellSidebar, useShortcutOverPage } from '@/lib/use-shell-sidebar';
import SidebarBody from './sidebar-body.vue';
import { SIDEBAR_ID } from './sidebar-id';

// Below its breakpoint the sidebar is a sheet over the page even when it never collapses, so that a phone or a
// portrait tablet keeps its width for the page.
const panel = usePanel();
const t = useTranslator();
const { overPage, collapsed, openOverPage, setOpenOverPage } = useShellSidebar();
const covers = computed(() => overPage.value && openOverPage.value);
useShortcutOverPage();
useCoversWindowBottom(covers);
useCloseOnVisit(covers, () => setOpenOverPage(false));

// The sidebar sits at the inline start: the left edge, or the right in a right-to-left page.
const direction = useDirection();
const side = computed(() => (direction.value === 'rtl' ? 'right' : 'left'));
const collapsible = computed(() => panel.value.sidebar?.collapsible ?? 'icon');
// The registry gives a sidebar that never collapses no variant, which the frame beside it reads, and lets it scroll
// away with the page.
const fixed = { 'data-variant': 'inset', class: 'peer sticky top-0 h-svh p-2' };
</script>

<template>
    <Sheet v-if="overPage" :open="openOverPage" @update:open="setOpenOverPage">
        <SheetContent
            :side="side"
            :show-close-button="false"
            data-halogen-sidebar=""
            data-halogen-state="expanded"
            data-sidebar="sidebar"
            data-slot="sidebar"
            data-mobile="true"
            class="w-72 gap-0 bg-sidebar p-0 text-sidebar-foreground"
        >
            <SheetHeader class="sr-only">
                <SheetTitle>{{ t('layout.sidebar.heading') }}</SheetTitle>
            </SheetHeader>
            <div class="flex h-full w-full flex-col"><SidebarBody /></div>
            <SheetClose :aria-label="t('layout.close')">
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-sm" class="absolute end-2 top-2" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <XIcon aria-hidden="true" />
            </SheetClose>
        </SheetContent>
    </Sheet>
    <Sidebar
        v-else
        v-bind="collapsible === 'none' ? fixed : {}"
        :id="SIDEBAR_ID"
        :side="side"
        :collapsible="collapsible"
        variant="inset"
        data-halogen-sidebar=""
        :data-halogen-state="collapsed ? 'collapsed' : 'expanded'"
        role="complementary"
        :aria-label="t('layout.sidebar.heading')"
    >
        <SidebarBody />
        <!-- Its line runs beside the page's frame, between the round corners. -->
        <SidebarRail
            v-if="collapsible !== 'none'"
            :aria-label="t('layout.sidebar.toggle')"
            :title="undefined"
            class="after:-ms-0.5 after:inset-y-[calc(var(--spacing)*2+var(--radius-xl))]"
        />
    </Sidebar>
</template>
