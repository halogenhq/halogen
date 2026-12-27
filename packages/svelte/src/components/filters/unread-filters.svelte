<script lang="ts">
    import type { Filter, FilterValue } from '@halogenhq/core';
    import { unreadFilters } from '@halogenhq/core/filters';
    import { usePage } from '@inertiajs/svelte';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // A link's filters that the server couldn't read, which the list would leave out in silence.
    let { filters, kept, namespace }: { filters: Filter[]; kept: Record<string, FilterValue>; namespace?: string } =
        $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const page = usePage();
    const notice = $derived(unreadFilters({ filters, kept, namespace }, page.url, t, locale.current));
</script>

{#if notice}<p class="text-sm text-muted-foreground" role="status">{notice}</p>{/if}
