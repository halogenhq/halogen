<script setup lang="ts">
import { PanelLeftIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useSidebar } from './context';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const { toggleSidebar } = useSidebar();
</script>

<template>
    <Button
        data-sidebar="trigger"
        data-slot="sidebar-trigger"
        variant="ghost"
        size="icon-sm"
        :class="cn(className)"
        @click="toggleSidebar"
    >
        <PanelLeftIcon class="rtl:rotate-180" />
        <span class="sr-only">Toggle Sidebar</span>
    </Button>
</template>
