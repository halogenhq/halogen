<script lang="ts">
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';

    const t = useTranslator();
</script>

<!-- Where the user has removed every widget. -->
<EmptyState
    class="rounded-xl border border-dashed"
    title={t('widgets.layout.empty')}
    description={t('widgets.layout.empty_description')}
/>
