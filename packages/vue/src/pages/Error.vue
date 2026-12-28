<script lang="ts">
import { isMember, translator, type ErrorProps, type SharedProps } from '@halogenhq/core';
import { errorParts, errorTitle, parentItem, waysOn, type FailedPage } from '@halogenhq/core/error-page';
import { h } from 'vue';
import ErrorText from '@/components/error-text.vue';
import type { LayoutProps } from '@/types';

type Props = Pick<ErrorProps, 'error' | 'denial' | 'requestId'> & Pick<FailedPage, 'description' | 'loadFailed'>;

// A member's page is in the panel's layout, and anyone else's in none (`app.ts`), so this gives the props alone.
export function errorLayout(props: Props & SharedProps): LayoutProps {
    const t = translator(props);
    const title = errorTitle(t, props);
    const item = parentItem(props);
    const parts = errorParts(t, props);
    return {
        title,
        description: parts.length === 1 ? parts[0].text : h(ErrorText, { parts }),
        breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
    };
}
</script>

<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { Brand } from '@/components/brand-logo';
import ErrorActions from '@/components/error-actions.vue';
import { Card, CardContent } from '@/components/ui/card';
import { useTranslator } from '@/lib/i18n';

// A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
defineOptions({ layout: (props: Props & SharedProps) => errorLayout(props) });
const { error, denial, description, requestId, loadFailed } = defineProps<Props>();
const page = usePage();
const t = useTranslator();
const failed = computed(() => ({ error, denial, description, requestId, loadFailed }));
const title = computed(() => errorTitle(t, failed.value));
const member = computed(() => isMember(page.props));
const ways = computed(() => waysOn(page.props, t, failed.value));
</script>

<template>
    <ErrorActions v-if="member" :ways="ways" />
    <main
        v-else
        :data-halogen-density="page.props.panel?.density"
        data-halogen-auth-page=""
        class="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-5 text-center sm:bg-sidebar sm:p-6"
    >
        <Head :title="page.props.panel ? `${title} · ${page.props.panel.brandName}` : title" />
        <Brand v-if="page.props.panel" :panel="page.props.panel" />
        <Card
            data-halogen-card=""
            data-halogen-auth-card=""
            class="w-full max-w-md [--card-spacing:0px] max-sm:rounded-none max-sm:bg-transparent max-sm:ring-0 sm:[--card-spacing:--spacing(6)]"
        >
            <CardContent class="flex flex-col items-center gap-5">
                <div class="flex flex-col items-center gap-1">
                    <p v-if="!loadFailed" class="text-sm font-medium text-muted-foreground">{{ error.status }}</p>
                    <h1 class="text-2xl font-semibold tracking-tight">{{ title }}</h1>
                    <p class="mt-1 text-sm text-pretty text-muted-foreground">
                        <ErrorText :parts="errorParts(t, failed)" />
                    </p>
                </div>
                <ErrorActions class="justify-center" :ways="ways" />
            </CardContent>
        </Card>
    </main>
</template>
