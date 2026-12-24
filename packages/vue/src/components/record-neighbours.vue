<script setup lang="ts">
import {
    formatNumber,
    recordCacheTag,
    resourceCacheTag,
    withList,
    type RecordNavigation,
    type Resource,
} from '@halogenhq/core';
import { config, Link, router } from '@inertiajs/vue3';
import { ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { NameTip, SharedTips } from '@/components/patterns/tip';
import { ButtonGroup } from '@/components/ui/button-group';
import { useTranslator } from '@/lib/i18n';
import { useLocale, usePanel } from '@/lib/panel-context';
import { useKeyBindings } from '@/lib/use-key-bindings';

// The links of `RecordNavigation`, whose code loads for a page that a list led to.
const { neighbours, resource, page, list } = defineProps<{
    neighbours: RecordNavigation;
    resource: Resource;
    page: 'view' | 'edit';
    list: string;
}>();
const panel = usePanel();
const t = useTranslator();
const locale = useLocale();

function linkTo(name: 'previous' | 'next', key: string | null) {
    const record = `${panel.value.path}/${resource.slug}/${encodeURIComponent(key ?? '')}`;
    return {
        name,
        icon: name === 'previous' ? ChevronLeftIcon : ChevronRightIcon,
        label: t(`resources.navigation.${name}`),
        url: key === null ? null : withList(page === 'edit' ? `${record}/edit` : record, record, list),
        cacheTags: key === null ? [] : [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, key)],
    };
}
const links = computed(() => [linkTo('previous', neighbours.previous), linkTo('next', neighbours.next)]);

useKeyBindings(() =>
    links.value.map(({ name, label, url }) => ({
        id: `halogen:${name}-record`,
        label,
        keys: name === 'previous' ? 'k' : 'j',
        isEnabled: () => url !== null,
        run: () => url !== null && router.visit(url),
    })),
);

const count = (value: number) => formatNumber(value, { locale: locale.value.formattingLocale }) ?? '';
const place = computed(() => {
    const { position, total } = neighbours;
    if (position === null) return undefined;
    if (total === null) return count(position);
    return t('resources.navigation.position', { position: count(position), total: count(total) });
});
</script>

<template>
    <!-- One tooltip of both links, outside the button group, which rounds its last part. -->
    <SharedTips v-if="neighbours.previous !== null || neighbours.next !== null">
        <nav :aria-label="t('resources.navigation.label')" class="flex items-center gap-2">
            <span
                v-if="place !== undefined"
                class="text-sm whitespace-nowrap text-muted-foreground tabular-nums @max-lg:sr-only"
                >{{ place }}</span
            >
            <ButtonGroup>
                <NameTip v-for="link in links" :key="link.name" :name="link.label">
                    <template #render="{ props }">
                        <Button
                            variant="outline"
                            size="icon"
                            :disabled="link.url === null"
                            focusable-when-disabled
                            v-bind="props"
                        >
                            <template v-if="link.url !== null" #render="{ props: button, children }">
                                <Link
                                    :href="link.url"
                                    prefetch="click"
                                    :cache-for="config.get('prefetch.cacheFor')"
                                    :cache-tags="link.cacheTags"
                                    v-bind="button"
                                    ><component :is="children"
                                /></Link>
                            </template>
                            <component :is="link.icon" aria-hidden="true" class="rtl:rotate-180" />
                        </Button>
                    </template>
                </NameTip>
            </ButtonGroup>
        </nav>
    </SharedTips>
</template>
