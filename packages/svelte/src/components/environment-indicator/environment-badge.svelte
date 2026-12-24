<script lang="ts">
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // `chip` styles the badge that the eye reads, so that one hidden from it still names the environment to a screen
    // reader.
    let { class: className, chip }: { class?: string; chip?: string } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const environment = $derived(panel.current.environment);
</script>

{#if environment}
    <span data-halogen-environment="badge" class={cn('flex max-w-40 min-w-0', className)}>
        <span class="sr-only">{t('layout.environment', { name: environment.label })}</span>
        <span aria-hidden="true" class={cn('flex min-w-0', chip)}>
            <StatusBadge color={environment.color}>{environment.label}</StatusBadge>
        </span>
    </span>
{/if}
