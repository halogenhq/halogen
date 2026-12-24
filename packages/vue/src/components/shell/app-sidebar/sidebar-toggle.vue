<script setup lang="ts">
import { PanelLeftIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { SIDEBAR_KEYS, useShellSidebar } from '@/lib/use-shell-sidebar';
import { SIDEBAR_ID } from './sidebar-id';

// Pulled out by its class where its icon, rather than its box, lines up with what is under it.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const t = useTranslator();
const { overPage, expanded, toggle } = useShellSidebar();
</script>

<template>
    <NameTip :name="t('layout.sidebar.toggle')" :keys="SIDEBAR_KEYS" :container="body">
        <template #render="{ props }">
            <Button
                variant="ghost"
                size="icon-sm"
                :class="className"
                v-bind="props"
                data-sidebar="trigger"
                :aria-expanded="expanded"
                :aria-controls="overPage ? undefined : SIDEBAR_ID"
                @click="toggle"
            >
                <PanelLeftIcon aria-hidden="true" class="rtl:rotate-180" />
            </Button>
        </template>
    </NameTip>
</template>
