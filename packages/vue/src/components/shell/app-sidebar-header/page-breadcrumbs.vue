<script setup lang="ts">
import { backCrumb, type BreadcrumbItem as Crumb, type SubNavigationItem } from '@halogenhq/core';
import { ArrowLeftIcon } from '@lucide/vue';
import { computed } from 'vue';
import PanelLink from '@/components/panel-link.vue';
import { Button } from '@/components/patterns/button';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import ToggleDivider from './toggle-divider.vue';

// A lone crumb that only repeats the page's heading is left out. Below `sm`, a link back to the page above stands for
// them, named by that crumb's title alone, which the arrow reads as back. `withTitle` shows the page's name where no
// crumb does, for the eye alone, since the heading has it, and leaves the link its arrow.
const {
    title,
    breadcrumbs,
    tabs,
    afterToggle = false,
    withTitle = false,
} = defineProps<{
    title: string;
    breadcrumbs: Crumb[];
    tabs?: SubNavigationItem[];
    afterToggle?: boolean;
    withTitle?: boolean;
}>();
const panel = usePanel();
const t = useTranslator();
const crumbs = computed(() =>
    panel.value.withoutBreadcrumbs || (breadcrumbs.length === 1 && breadcrumbs[0].title === title) ? [] : breadcrumbs,
);
const back = computed(() => {
    const crumb = backCrumb(crumbs.value, tabs);
    return crumb?.href ? { title: crumb.title, href: crumb.href } : undefined;
});

// A crumb keeps its own width up to 5rem, its automatic minimum, so a long record's title gives way before the short
// words around it.
const CRUMB = 'w-20 min-w-auto basis-[max-content]';
</script>

<template>
    <ToggleDivider v-if="afterToggle && (crumbs.length > 0 || withTitle)" class="max-sm:hidden" />
    <Breadcrumb
        v-if="crumbs.length > 0"
        data-halogen-breadcrumbs=""
        :aria-label="t('layout.breadcrumbs')"
        class="hidden min-w-0 flex-1 sm:block"
    >
        <BreadcrumbList class="flex-nowrap">
            <template v-for="(crumb, index) in crumbs" :key="index">
                <BreadcrumbSeparator v-if="index > 0" />
                <BreadcrumbItem :class="CRUMB">
                    <BreadcrumbPage v-if="index === crumbs.length - 1" class="truncate">{{
                        crumb.title
                    }}</BreadcrumbPage>
                    <BreadcrumbLink v-else-if="crumb.href" class="truncate">
                        <template #render="{ props }">
                            <PanelLink :href="crumb.href" v-bind="props">{{ crumb.title }}</PanelLink>
                        </template>
                    </BreadcrumbLink>
                    <span v-else class="truncate">{{ crumb.title }}</span>
                </BreadcrumbItem>
            </template>
        </BreadcrumbList>
    </Breadcrumb>
    <!-- It gives way to the bar's buttons, which the button's own `shrink-0` wouldn't. A title without room for a word of
        it wraps out of the button's one line, which leaves the arrow. The cut takes a hit area too, so the button itself
        is a coarse pointer's target. -->
    <Button
        v-if="back"
        variant="ghost"
        size="sm"
        class="min-w-7 shrink-999 flex-wrap content-start justify-start gap-y-0 overflow-hidden px-1.5 sm:hidden pointer-coarse:h-11 pointer-coarse:min-w-11"
        :aria-label="t('layout.back', { title: back.title })"
    >
        <template #render="{ props, children }">
            <PanelLink :href="back.href" v-bind="props"><component :is="children" /></PanelLink>
        </template>
        <span class="flex h-full items-center"><ArrowLeftIcon class="rtl:rotate-180" /></span>
        <span v-if="!withTitle" class="flex h-full max-w-max min-w-0 grow basis-12 items-center">
            <span class="truncate">{{ back.title }}</span>
        </span>
    </Button>
    <!-- A phone's bar has the height for two lines and little width. The room before the title is already in the arrow's
        target. -->
    <span
        v-if="withTitle"
        aria-hidden="true"
        :class="
            cn(
                'min-w-0 flex-1 text-sm font-medium max-sm:line-clamp-2 max-sm:leading-tight sm:truncate',
                crumbs.length > 0 && 'sm:hidden pointer-coarse:-ms-4',
            )
        "
        >{{ title }}</span
    >
</template>
