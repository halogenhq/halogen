<script setup lang="ts">
import type { HomeRecord } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { computed } from 'vue';
import PanelLink from '@/components/panel-link.vue';
import { NavIcon } from '@/components/shell/nav-main';
import { Card } from '@/components/ui/card';
import { Item, ItemContent, ItemGroup, ItemMedia } from '@/components/ui/item';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

const { records } = defineProps<{ records: HomeRecord[] }>();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const rows = computed(() =>
    records.map((record) => ({
        record,
        opened: formatDate(record.openedAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
    })),
);
</script>

<template>
    <Card data-halogen-card="" class="py-0">
        <ItemGroup class="gap-0 divide-y">
            <div v-for="{ record, opened } in rows" :key="record.url" role="listitem">
                <Item
                    class="flex-nowrap rounded-none border-0 px-4 focus-visible:ring-ring focus-visible:ring-inset pointer-coarse:min-h-11"
                >
                    <template #render="{ props, children }">
                        <PanelLink v-bind="props" :href="record.url"><component :is="children" /></PanelLink>
                    </template>
                    <ItemMedia variant="icon" class="text-muted-foreground"><NavIcon :link="record" /></ItemMedia>
                    <!-- The resource's name wraps under a title that leaves it no room. -->
                    <ItemContent class="min-w-0 flex-row flex-wrap items-baseline gap-x-2 gap-y-0">
                        <span class="max-w-full truncate font-medium">{{ record.title }}</span>
                        <span class="max-w-full truncate text-muted-foreground">{{ record.label }}</span>
                    </ItemContent>
                    <time
                        v-if="opened"
                        :datetime="opened.machine"
                        :title="opened.full"
                        class="shrink-0 text-muted-foreground"
                        >{{ opened.text }}</time
                    >
                </Item>
            </div>
        </ItemGroup>
    </Card>
</template>
