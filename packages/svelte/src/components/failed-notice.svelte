<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let { children, retry }: { children: Snippet; retry: () => void } = $props();
    const t = useTranslator();
</script>

<div
    role="alert"
    class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border p-3 text-start text-sm text-muted-foreground"
>
    <div class="min-w-0 wrap-anywhere">{@render children()}</div>
    <Button type="button" variant="outline" size="sm" onclick={() => retry()}>{t('errors.actions.retry')}</Button>
</div>
