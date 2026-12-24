<script lang="ts">
    import { useTranslator } from '@/lib/i18n';

    let { id }: { id: string } = $props();
    const t = useTranslator();
</script>

<!-- Every handle of a list points to them by its id, for screen readers alone. -->
<span {id} hidden>{t('forms.fields.sortable.instructions')}</span>
