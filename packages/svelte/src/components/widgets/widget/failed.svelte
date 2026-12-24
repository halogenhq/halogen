<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import { Button } from '@/components/patterns/button';
    import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
    import { useTranslator } from '@/lib/i18n';

    // A table's card has no heading but the table's own, which didn't come.
    let { prop, heading }: { prop: string; heading?: string | null } = $props();
    const t = useTranslator();
</script>

<div class="flex flex-col gap-4">
    {#if heading}
        <h2 class="text-base font-medium">{heading}</h2>
    {/if}
    <Alert>
        <AlertDescription>{t('widgets.failed')}</AlertDescription>
        <AlertAction>
            <Button variant="outline" size="xs" onclick={() => router.reload({ only: [prop] })}>
                {t('widgets.retry')}
            </Button>
        </AlertAction>
    </Alert>
</div>
