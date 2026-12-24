<script lang="ts">
import { isWriting } from '@halogenhq/core';
import type { PageProps, PendingVisit } from '@inertiajs/core';
import { Link, router } from '@inertiajs/vue3';

// A background reload that the leaving page starts while the instant page resolves its component, such as a widget's
// that comes into view after the click, would take the page over as one in flight would. The page's request, which
// starts once the instant page is in, lets them run again.
function holdBackgroundReloads() {
    const refuse = router.on('before', ({ detail: { visit } }) => !visit.async || visit.prefetch);
    const release = router.on('start', ({ detail: { visit } }) => {
        if (visit.async) return;
        refuse();
        release();
    });
}

// The header and the form's actions stay empty until the server says what they are.
function createPageProps(props: PageProps, shared: Partial<PageProps>) {
    return { ...shared, resource: props.resource, formActions: {}, headerActions: [], actionStates: {} };
}
</script>

<script setup lang="ts">
// An instant visit: the page renders from the shared props and the resource's schema, which the browser keeps as a
// `once` prop, while the server answers with the rest. The form's state outlives the response, so nothing typed in the
// meantime is lost. The visit cancels the page's background reloads (a list's tab counts, the navigation's badges, a
// widget's data), as in Inertia 3.11 one that answers while the instant page resolves its component takes the page
// over. A write in flight is never cancelled, and the background reloads wait for it anyway (`isWriting`).
const { href, onBefore } = defineProps<{ href: string; onBefore?: (visit: PendingVisit) => boolean | void }>();

function before(visit: PendingVisit) {
    if (onBefore?.(visit) === false) return false;
    if (isWriting()) return;
    router.cancelAll({ sync: false, prefetch: false });
    holdBackgroundReloads();
}
</script>

<template>
    <Link :href="href" component="Halogen/Resources/Create" :page-props="createPageProps" :on-before="before"
        ><slot
    /></Link>
</template>
