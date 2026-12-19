<script setup lang="ts">
import { computed, type HTMLAttributes } from 'vue';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useSidebar } from './context';

defineOptions({ inheritAttrs: false });

const SIDEBAR_WIDTH_MOBILE = '18rem';

const {
    side = 'left',
    variant = 'sidebar',
    collapsible = 'offcanvas',
    dir,
    description,
    class: className,
} = defineProps<{
    side?: 'left' | 'right';
    variant?: 'sidebar' | 'floating' | 'inset';
    collapsible?: 'offcanvas' | 'icon' | 'none';
    dir?: HTMLAttributes['dir'];
    // The mobile sheet's description, which the catalog has no key for.
    description?: string;
    class?: HTMLAttributes['class'];
}>();

const t = useTranslator();
const { isMobile, state, openMobile, setOpenMobile } = useSidebar();
const floats = computed(() => variant === 'floating' || variant === 'inset');

const staticClasses = 'flex h-full w-(--sidebar-width) flex-col bg-sidebar text-sidebar-foreground';
const mobileClasses = 'w-(--sidebar-width) bg-sidebar p-0 text-sidebar-foreground [&>button]:hidden';
const mobileHeaderClasses = 'sr-only';
const mobileBodyClasses = 'flex h-full w-full flex-col';
const classes = 'group peer hidden text-sidebar-foreground md:block';
const gapClasses = [
    'relative w-(--sidebar-width) bg-transparent transition-[width] duration-200 ease-linear',
    'group-data-[collapsible=offcanvas]:w-0',
    'group-data-[side=right]:rotate-180',
];
const gapFloatingClasses = 'group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]';
const gapDockedClasses = 'group-data-[collapsible=icon]:w-(--sidebar-width-icon)';
const containerClasses =
    'fixed inset-y-0 z-10 hidden h-svh w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear data-[side=left]:left-0 data-[side=left]:group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)] data-[side=right]:right-0 data-[side=right]:group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)] md:flex';
const containerFloatingClasses =
    'p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]';
const containerDockedClasses =
    'group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-e group-data-[side=right]:border-s';
const innerClasses =
    'flex size-full flex-col bg-sidebar group-data-[variant=floating]:rounded-lg group-data-[variant=floating]:shadow-sm group-data-[variant=floating]:ring-1 group-data-[variant=floating]:ring-sidebar-border';
</script>

<template>
    <div v-if="collapsible === 'none'" data-slot="sidebar" :class="cn(staticClasses, className)" v-bind="$attrs">
        <slot />
    </div>
    <Sheet v-else-if="isMobile" :open="openMobile" @open-change="setOpenMobile">
        <SheetContent
            :dir="dir"
            data-sidebar="sidebar"
            data-slot="sidebar"
            data-mobile="true"
            :class="mobileClasses"
            :style="{ '--sidebar-width': SIDEBAR_WIDTH_MOBILE }"
            :side="side"
        >
            <SheetHeader :class="mobileHeaderClasses">
                <SheetTitle>{{ t('layout.sidebar.heading') }}</SheetTitle>
                <SheetDescription v-if="description">{{ description }}</SheetDescription>
            </SheetHeader>
            <div :class="mobileBodyClasses"><slot /></div>
        </SheetContent>
    </Sheet>
    <div
        v-else
        :class="classes"
        :data-state="state"
        :data-collapsible="state === 'collapsed' ? collapsible : ''"
        :data-variant="variant"
        :data-side="side"
        data-slot="sidebar"
    >
        <div data-slot="sidebar-gap" :class="cn(gapClasses, floats ? gapFloatingClasses : gapDockedClasses)" />
        <div
            data-slot="sidebar-container"
            :data-side="side"
            :class="cn(containerClasses, floats ? containerFloatingClasses : containerDockedClasses, className)"
            v-bind="$attrs"
        >
            <div data-sidebar="sidebar" data-slot="sidebar-inner" :class="innerClasses">
                <slot />
            </div>
        </div>
    </div>
</template>
