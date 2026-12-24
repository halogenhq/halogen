<script lang="ts">
    import { useTranslator } from '@/lib/i18n';

    let { uploading, failure }: { uploading: number; failure?: string } = $props();
    const t = useTranslator();
</script>

{#if uploading > 0}
    <p role="status" class="text-sm text-muted-foreground">{t('forms.fields.editor.uploading')}</p>
{/if}
{#if failure}<p role="alert" class="text-sm text-destructive">{failure}</p>{/if}
