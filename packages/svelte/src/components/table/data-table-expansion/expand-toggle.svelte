<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let {
        expanded,
        controls,
        title,
        inline,
        onToggle,
    }: {
        expanded: boolean;
        controls: string;
        title: string;
        // A card's first line, which the toggle keeps to, as the card's actions beside it do.
        inline?: boolean;
        onToggle: () => void;
    } = $props();

    const t = useTranslator();
</script>

<Button
    class={cn(inline && 'size-6')}
    type="button"
    variant="ghost"
    size="icon-sm"
    aria-expanded={expanded}
    aria-controls={controls}
    aria-label={t(expanded ? 'table.expand.hide' : 'table.expand.show', { title })}
    onclick={() => onToggle()}
>
    <ChevronRightIcon
        class={cn('transition-transform duration-100', expanded ? 'rotate-90' : 'rtl:rotate-180')}
        aria-hidden="true"
    />
</Button>
