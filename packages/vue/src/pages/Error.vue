<script lang="ts">
import {
    describeError,
    errorDescription,
    isMember,
    matches,
    navigationItems,
    translator,
    type ErrorProps,
    type Panel,
    type SharedProps,
    type Translator,
} from '@halogenhq/core';
import type { LayoutProps } from '@/types';

type Props = Pick<ErrorProps, 'error'> & {
    // What the page says in place of its status's message, as for a host's page that doesn't render.
    description?: string;
    // A page whose code failed to load says so in place of its status, and offers to load it again.
    loadFailed?: boolean;
};

// The sidebar's item that the page's URL sits under, such as Posts.
function parentItem(panel?: Partial<Panel>) {
    const url = window.location.pathname + window.location.search;
    return navigationItems(panel?.navigation ?? []).find(
        (candidate) => candidate.url !== url && matches(candidate.activePattern, url),
    );
}

// The navigation's item that the panel's home leads to, such as a portal's drafts, the dashboard when the home is the
// panel's own, or else the panel.
function homeLabel(panel: Panel, t: Translator) {
    if (panel.homeUrl === undefined) return panel.homeLabel ?? t('pages.dashboard.title');
    const item = navigationItems(panel.navigation ?? []).find((candidate) => candidate.url === panel.homeUrl);
    return item?.label ?? panel.brandName;
}

// A member's page is in the panel's layout, and anyone else's in none (`app.ts`), so this gives the props alone.
export function errorLayout(props: Props & SharedProps): LayoutProps {
    const t = translator(props);
    const title = props.loadFailed ? t('errors.load_failed') : describeError(t, props.error.status).title;
    const item = parentItem(props.panel);
    return {
        title,
        description: props.description ?? errorDescription(t, props.error),
        breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
    };
}
</script>

<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import ErrorActions from '@/components/error-actions.vue';
import { useTranslator } from '@/lib/i18n';

// A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
// A page opened in a new tab has no way back, so a logged-in user also has a link to the page's list, such as Posts, or
// to the panel's home, and a guest the login.
defineOptions({ layout: (props: Props & SharedProps) => errorLayout(props) });
const { error, description, loadFailed } = defineProps<Props>();
const page = usePage();
const t = useTranslator();
const title = computed(() => (loadFailed ? t('errors.load_failed') : describeError(t, error.status).title));
const member = computed(() => isMember(page.props));
const back = computed(() => {
    const { panel, auth } = page.props;
    if (!auth?.user) return undefined;
    const list = member.value ? parentItem(panel) : undefined;
    return { url: list?.url ?? panel.homeUrl ?? (panel.path || '/'), label: list?.label ?? homeLabel(panel, t) };
});
</script>

<template>
    <ErrorActions v-if="member" :load-failed="loadFailed" :back="back" />
    <main
        v-else
        :data-halogen-density="page.props.panel?.density"
        class="flex min-h-svh flex-col items-center justify-center gap-4 bg-background p-4 text-center md:p-6"
    >
        <Head :title="title" />
        <div class="flex max-w-md flex-col items-center gap-1">
            <p v-if="!loadFailed" class="text-sm font-medium text-muted-foreground">{{ error.status }}</p>
            <h1 class="text-2xl font-semibold tracking-tight">{{ title }}</h1>
            <p class="mt-1 text-sm text-pretty text-muted-foreground">
                {{ description ?? errorDescription(t, error) }}
            </p>
        </div>
        <ErrorActions
            class="justify-center"
            :load-failed="loadFailed"
            :back="back"
            :login-url="page.props.panel?.loginUrl"
        />
    </main>
</template>
