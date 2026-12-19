<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useSidebar } from './context';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const t = useTranslator();
const { toggleSidebar } = useSidebar();

const classes = [
    'absolute inset-y-0 z-20 hidden w-4 transition-all ease-linear group-data-[side=left]:-right-4 group-data-[side=right]:left-0 after:absolute after:inset-y-0 after:start-1/2 after:w-[2px] hover:after:bg-sidebar-border sm:flex ltr:-translate-x-1/2 rtl:-translate-x-1/2',
    'in-data-[side=left]:cursor-w-resize rtl:in-data-[side=left]:cursor-e-resize in-data-[side=right]:cursor-e-resize rtl:in-data-[side=right]:cursor-w-resize',
    '[[data-side=left][data-state=collapsed]_&]:cursor-e-resize rtl:[[data-side=left][data-state=collapsed]_&]:cursor-w-resize [[data-side=right][data-state=collapsed]_&]:cursor-w-resize rtl:[[data-side=right][data-state=collapsed]_&]:cursor-e-resize',
    'group-data-[collapsible=offcanvas]:translate-x-0 rtl:group-data-[collapsible=offcanvas]:-translate-x-0 group-data-[collapsible=offcanvas]:after:start-full hover:group-data-[collapsible=offcanvas]:bg-sidebar',
    '[[data-side=left][data-collapsible=offcanvas]_&]:-end-2',
    '[[data-side=right][data-collapsible=offcanvas]_&]:-start-2',
];
</script>

<template>
    <button
        data-sidebar="rail"
        data-slot="sidebar-rail"
        :aria-label="t('layout.sidebar.toggle')"
        tabindex="-1"
        :title="t('layout.sidebar.toggle')"
        :class="cn(classes, className)"
        @click="toggleSidebar"
    />
</template>
