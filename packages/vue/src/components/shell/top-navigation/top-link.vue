<script setup lang="ts">
import { computed } from 'vue';
import { NavBadge, NavIcon, NavLinkElement, type NavLink } from '@/components/shell/nav-main';
import { NavigationMenuLink } from '@/components/ui/navigation-menu';

const { item } = defineProps<{ item: NavLink }>();
const badge = computed(() => (item.badge ? `top-nav-badge-${item.url}` : undefined));
</script>

<template>
    <NavigationMenuLink :current="item.active">
        <template #render="{ props, children }">
            <NavLinkElement :item="item" :aria-describedby="badge" v-bind="props">
                <component :is="children" />
            </NavLinkElement>
        </template>
        <NavIcon :link="item" />
        <span class="flex-1 truncate">{{ item.label }}</span>
        <NavBadge v-if="item.badge" :id="badge" :badge="item.badge" />
    </NavigationMenuLink>
</template>
