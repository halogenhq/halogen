<script setup lang="ts">
import { linkCacheTags } from '@halogenhq/core';
import { computed } from 'vue';
import PanelLink from '@/components/panel-link.vue';
import { Item, ItemContent, ItemTitle } from '@/components/ui/item';
import { usePanel } from '@/lib/panel-context';

const panel = usePanel();
const items = computed(() => (panel.value.navigation ?? []).flatMap((group) => group.items));
</script>

<template>
    <div class="grid grid-cols-[repeat(auto-fill,minmax(min(16rem,100%),1fr))] gap-4">
        <Item v-for="item in items" :key="item.url" variant="outline" data-halogen-card="">
            <template #render="{ props, children }">
                <PanelLink :href="item.url" prefetch :cache-tags="linkCacheTags(panel.path, item.url)" v-bind="props">
                    <component :is="children" />
                </PanelLink>
            </template>
            <ItemContent>
                <ItemTitle>{{ item.label }}</ItemTitle>
            </ItemContent>
        </Item>
    </div>
</template>
