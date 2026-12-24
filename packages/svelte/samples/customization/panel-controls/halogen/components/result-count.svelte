<script lang="ts">
    import { formatNumber } from '@halogenhq/core';
    import { useFormattingLocale, useIsBelow, useIsWriting, useTranslator } from '@halogenhq/svelte';

    let { count }: { count: number } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const isSaving = useIsWriting();
    const isPhone = useIsBelow(() => 'sm');
</script>

<p aria-busy={isSaving.current}>
    {isPhone.current ? formatNumber(count, { locale: locale.current }) : t('controls.results', { count })}
</p>
