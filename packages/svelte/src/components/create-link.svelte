<script module lang="ts">
    import type { PageProps } from '@inertiajs/core';

    // The header and the form's actions stay empty until the server says what they are.
    function createPageProps(props: PageProps, shared: Partial<PageProps>) {
        return { ...shared, resource: props.resource, formActions: {}, headerActions: [], actionStates: {} };
    }
</script>

<script lang="ts">
    import { isWriting, holdBackgroundReloads } from '@halogenhq/core';
    import { Link, router } from '@inertiajs/svelte';
    import type { LinkProps } from '@/lib/link-props';

    // An instant visit: the page renders from the shared props and the resource's schema, which the browser keeps as a
    // `once` prop, while the server answers with the rest. The form's state outlives the response, so nothing typed in
    // the meantime is lost. The visit cancels the page's background reloads (a list's tab counts, the navigation's
    // badges, a widget's data), as in Inertia 3.11 one that answers while the instant page resolves its component takes
    // the page over. A write in flight is never cancelled, and the background reloads wait for it anyway (`isWriting`).
    let { onbefore, ...props }: LinkProps = $props();

    // `Link` gives the visit in an event, which `preventDefault` refuses.
    function start(event?: Event) {
        (onbefore as ((event?: Event) => void) | undefined)?.(event);
        if (event?.defaultPrevented || isWriting()) return;
        router.cancelAll({ sync: false, prefetch: false });
        holdBackgroundReloads();
    }
</script>

<Link {...props} component="Halogen/Resources/Create" pageProps={createPageProps} onbefore={start} />
