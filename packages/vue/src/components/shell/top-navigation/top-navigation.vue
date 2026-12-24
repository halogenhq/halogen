<script setup lang="ts">
import Icon from '@/components/icon.vue';
import { useNavLinks, type NavLink } from '@/components/shell/nav-main';
import {
    NavigationMenu,
    NavigationMenuContent,
    NavigationMenuItem,
    NavigationMenuList,
    NavigationMenuTrigger,
    navigationMenuTriggerStyle,
} from '@/components/ui/navigation-menu';
import { useTranslator } from '@/lib/i18n';
import TopLink from './top-link.vue';

const { links } = useNavLinks();
const t = useTranslator();
const stateOf = (item: NavLink) => (item.active ? 'active' : 'inactive');
const isCurrent = (items: NavLink[]) => items.some((item) => item.active || item.childActive);
</script>

<template>
    <NavigationMenu :aria-label="t('layout.navigation')" data-halogen-navigation="" class="min-w-0">
        <NavigationMenuList>
            <NavigationMenuItem
                v-for="item in links.ungrouped.flatMap((link) => [link, ...link.children])"
                :key="item.url"
                data-halogen-navigation-item=""
                :data-halogen-state="stateOf(item)"
            >
                <TopLink :item="item" :class="navigationMenuTriggerStyle()" />
            </NavigationMenuItem>
            <NavigationMenuItem
                v-for="{ group, links: items } in links.grouped"
                :key="group.label"
                :value="group.label"
                data-halogen-navigation-group=""
            >
                <NavigationMenuTrigger :data-current="isCurrent(items) ? '' : undefined">
                    <Icon v-if="group.icon" :name="group.icon" />
                    {{ group.label }}
                </NavigationMenuTrigger>
                <NavigationMenuContent>
                    <ul class="flex w-64 flex-col gap-0.5">
                        <li
                            v-for="item in items"
                            :key="item.url"
                            data-halogen-navigation-item=""
                            :data-halogen-state="stateOf(item)"
                        >
                            <TopLink :item="item" />
                            <ul v-if="item.children.length > 0" class="ms-4 flex flex-col gap-0.5 border-s ps-1">
                                <li
                                    v-for="child in item.children"
                                    :key="child.url"
                                    data-halogen-navigation-item=""
                                    :data-halogen-state="stateOf(child)"
                                >
                                    <TopLink :item="child" />
                                </li>
                            </ul>
                        </li>
                    </ul>
                </NavigationMenuContent>
            </NavigationMenuItem>
        </NavigationMenuList>
    </NavigationMenu>
</template>
