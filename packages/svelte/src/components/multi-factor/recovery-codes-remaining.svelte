<script module lang="ts">
    // The count from which the user is told to make new ones.
    const LOW_RECOVERY_CODES = 3;
</script>

<script lang="ts">
    import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
    import { useTranslator } from '@/lib/i18n';

    let { count, canRegenerate }: { count: number; canRegenerate: boolean } = $props();
    const t = useTranslator();
    const isLow = $derived(count <= LOW_RECOVERY_CODES);
    const text = $derived(
        t(
            isLow && canRegenerate
                ? 'auth.multi_factor.recovery_codes.running_low'
                : 'auth.multi_factor.recovery_codes.remaining',
            { count },
        ),
    );
</script>

{#if !isLow}
    <p class="text-sm text-muted-foreground">{text}</p>
{:else}
    <p class="flex items-start gap-1.5 text-sm text-warning-text">
        <TriangleAlertIcon aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
        <span>{text}</span>
    </p>
{/if}
