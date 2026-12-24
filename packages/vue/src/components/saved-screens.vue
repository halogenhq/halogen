<script setup lang="ts">
import type { SavedScreen } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { Link } from '@inertiajs/vue3';
import { PinIcon, UsersIcon } from '@lucide/vue';
import { computed, useId } from 'vue';
import { Card, CardContent } from '@/components/ui/card';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemSeparator,
    ItemTitle,
} from '@/components/ui/item';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { screens } = defineProps<{ screens: SavedScreen[] }>();
const t = useTranslator();
const id = useId();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const rows = computed(() =>
    screens.map((screen) => ({
        screen,
        updated: formatDate(screen.updatedAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
    })),
);
</script>

<template>
    <Card>
        <CardContent>
            <ItemGroup>
                <template v-for="({ screen, updated }, index) in rows" :key="screen.id">
                    <ItemSeparator v-if="index > 0" class="my-0" />
                    <div role="listitem">
                        <Item size="sm">
                            <template #render="{ props, children }">
                                <Link
                                    :href="screen.url"
                                    :aria-labelledby="`${id}-${screen.id}-title`"
                                    :aria-describedby="`${id}-${screen.id}-meta`"
                                    v-bind="props"
                                >
                                    <component :is="children" />
                                </Link>
                            </template>
                            <!-- The meta wraps under a title that its row would squeeze. -->
                            <ItemContent class="min-w-0 basis-48">
                                <ItemTitle :id="`${id}-${screen.id}-title`">{{ screen.title }}</ItemTitle>
                                <ItemDescription v-if="screen.description">{{ screen.description }}</ItemDescription>
                            </ItemContent>
                            <ItemActions
                                :id="`${id}-${screen.id}-meta`"
                                class="flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground"
                            >
                                <span v-if="screen.pinned" class="flex items-center gap-1">
                                    <PinIcon aria-hidden="true" class="size-3.5" />
                                    {{ t('screens.pinned') }}
                                </span>
                                <span v-if="screen.isOwn && screen.shared" class="flex items-center gap-1">
                                    <UsersIcon aria-hidden="true" class="size-3.5" />
                                    {{ t('screens.shared') }}
                                </span>
                                <span v-if="!screen.isOwn && screen.owner">{{ screen.owner.name }}</span>
                                <time v-if="updated" :datetime="updated.machine" :title="updated.full">
                                    {{ updated.text }}
                                </time>
                            </ItemActions>
                        </Item>
                    </div>
                </template>
            </ItemGroup>
        </CardContent>
    </Card>
</template>
