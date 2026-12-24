<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { LogInIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';

const { placement, url } = defineProps<{ placement: 'sidebar' | 'topbar'; url: string }>();
const t = useTranslator();
</script>

<template>
    <SidebarMenu v-if="placement === 'sidebar'">
        <SidebarMenuItem>
            <SidebarMenuButton>
                <template #render="{ props, children }">
                    <Link :href="url" v-bind="props"><component :is="children" /></Link>
                </template>
                <LogInIcon aria-hidden="true" />
                <span>{{ t('layout.user_menu.login') }}</span>
            </SidebarMenuButton>
        </SidebarMenuItem>
    </SidebarMenu>
    <Button v-else variant="ghost" size="sm">
        <template #render="{ props, children }">
            <Link :href="url" v-bind="props"><component :is="children" /></Link>
        </template>
        <LogInIcon aria-hidden="true" />
        <span>{{ t('layout.user_menu.login') }}</span>
    </Button>
</template>
