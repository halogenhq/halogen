<script lang="ts">
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    let { onAsk }: { onAsk: (text: string) => void } = $props();

    const t = useTranslator();
    const panel = usePanel();
    const assistant = $derived(panel.current.assistant);
</script>

<div class="flex flex-col gap-4 overflow-y-auto px-4 py-10">
    {#if assistant?.description}
        <p class="text-muted-foreground">{assistant.description}</p>
    {/if}
    {#if assistant?.suggestions && assistant.suggestions.length > 0}
        <ul class="-mx-2.25 flex flex-col" aria-label={t('assistant.suggestions')}>
            {#each assistant.suggestions as suggestion (suggestion)}
                <li>
                    <Button
                        class="h-auto min-h-8 w-full justify-start py-1.5 text-start whitespace-normal"
                        variant="ghost"
                        onclick={() => onAsk(suggestion)}
                    >
                        <ArrowRightIcon
                            class="rtl:rotate-180"
                            data-icon="inline-start"
                            aria-hidden="true"
                        />{suggestion}
                    </Button>
                </li>
            {/each}
        </ul>
    {/if}
</div>
