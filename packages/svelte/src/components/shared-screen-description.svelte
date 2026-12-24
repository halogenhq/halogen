<script lang="ts">
    import type { ScreensShowProps } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { usePage } from '@inertiajs/svelte';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // Another user's screen keeps the words that the model wrote for its owner: its title, its description, its headings,
    // its labels and its text. Its figures are resolved for each viewer, and the header says whose its words are.
    const page = usePage<Pick<ScreensShowProps, 'view' | 'saved'>>();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const saved = $derived(page.props.saved);
    const date = $derived(
        saved && formatDate(saved.updatedAt, { format: 'date', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

{page.props.view.description}
{#if saved}
    <span class="block">
        {t('screens.written_by', { name: saved.owner?.name ?? t('screens.former_user'), date: date?.text ?? '' })}
    </span>
{/if}
