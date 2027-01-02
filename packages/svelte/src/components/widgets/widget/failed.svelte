<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import { Button } from '@/components/patterns/button';
    import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
    import { useTranslator } from '@/lib/i18n';

    // A table's card has no heading but the table's own, which didn't come. `error` comes in debug mode alone.
    let { prop, heading, error }: { prop: string; heading?: string | null; error?: string } = $props();
    const t = useTranslator();
</script>

<div class="flex flex-col gap-4">
    {#if heading}
        <h2 class="text-sm font-medium">{heading}</h2>
    {/if}
    <Alert>
        <AlertDescription>
            {t('widgets.failed')}
            {#if error}<code class="mt-1 block font-mono text-xs wrap-anywhere whitespace-pre-wrap">{error}</code>{/if}
        </AlertDescription>
        <AlertAction>
            <Button variant="outline" size="xs" onclick={() => router.reload({ only: [prop] })}>
                {t('widgets.retry')}
            </Button>
        </AlertAction>
    </Alert>
</div>
