<script setup lang="ts">
import type { HomeGuide } from '@halogenhq/core';
import { ArrowUpRightIcon } from '@lucide/vue';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Item, ItemContent, ItemDescription } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';
import CopyButton from './copy-button.vue';
import GuideRow from './guide-row.vue';

// What a panel without a resource needs first.
const { guide } = defineProps<{ guide: HomeGuide }>();
const t = useTranslator();
</script>

<template>
    <div class="flex max-w-2xl flex-col items-start gap-4">
        <Card data-halogen-card="" class="w-full gap-0 pb-0">
            <CardHeader>
                <CardTitle>
                    <h2>{{ t('home.resource') }}</h2>
                </CardTitle>
                <CardDescription>{{ t('home.resource_description') }}</CardDescription>
            </CardHeader>
            <CardContent class="py-4">
                <Item variant="outline" class="flex-nowrap border-input py-2">
                    <ItemContent class="min-w-0">
                        <code class="font-mono wrap-anywhere">{{ guide.resourceCommand }}</code>
                    </ItemContent>
                    <CopyButton :text="guide.resourceCommand" />
                </Item>
            </CardContent>
            <GuideRow :title="t('home.dashboard')" :text="guide.dashboardCommand" />
            <GuideRow :title="t('home.access')" :text="guide.accessFile">
                <ItemDescription v-if="guide.isLocal">{{ t('home.access_local') }}</ItemDescription>
            </GuideRow>
        </Card>
        <a
            :href="guide.docsUrl"
            target="_blank"
            rel="noopener noreferrer"
            class="relative hit-area inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
        >
            <span class="underline underline-offset-4">{{ t('home.docs') }}</span>
            <ArrowUpRightIcon aria-hidden="true" class="size-3.5" />
        </a>
    </div>
</template>
