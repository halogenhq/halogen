<script setup lang="ts">
import type { CreatableResource, NavigationItem } from '@halogenhq/core';
import { PlusIcon } from '@lucide/vue';
import PanelLink from '@/components/panel-link.vue';
import { Button } from '@/components/patterns/button';
import { NavIcon, NavLinkElement } from '@/components/shell/nav-main';
import { Item, ItemContent, ItemMedia, ItemTitle } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';

// The page's link covers its card, under the button that creates a record.
const { item, create } = defineProps<{ item: NavigationItem; create?: CreatableResource }>();
const t = useTranslator();
</script>

<template>
    <Item
        v-bind="{ role: 'listitem' }"
        variant="outline"
        data-halogen-card=""
        class="relative flex-nowrap rounded-xl bg-card px-4 has-[a:hover]:bg-muted/50"
    >
        <ItemMedia variant="icon" class="text-muted-foreground"><NavIcon :link="item" /></ItemMedia>
        <ItemContent class="min-h-7 min-w-0 justify-center">
            <ItemTitle class="line-clamp-2 wrap-anywhere">
                <NavLinkElement
                    :item="{ url: item.url, newTab: item.openUrlInNewTab, active: false }"
                    class="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring"
                    >{{ item.label }}</NavLinkElement
                >
            </ItemTitle>
        </ItemContent>
        <Button
            v-if="create"
            variant="outline"
            size="sm"
            class="relative z-1 shrink-0"
            :aria-label="t('resources.actions.new', { label: create.modelLabel })"
        >
            <template #render="{ props, children }">
                <PanelLink v-bind="props" :href="create.url"><component :is="children" /></PanelLink>
            </template>
            <PlusIcon data-icon="inline-start" />
            {{ t('home.new') }}
        </Button>
    </Item>
</template>
