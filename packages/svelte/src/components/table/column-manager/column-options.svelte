<script lang="ts">
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
    import { Button } from '@/components/patterns/button';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { useTranslator } from '@/lib/i18n';
    import WidthField from './width-field.svelte';

    // The width is a field, which a menu can't hold.
    let {
        label,
        name,
        group,
        width,
        onWidth,
        onMove,
    }: {
        label: string;
        name: string;
        group: string[];
        width: number | undefined;
        onWidth: (width: number | undefined) => void;
        onMove: (offset: -1 | 1) => void;
    } = $props();

    const t = useTranslator();
    const place = $derived(group.indexOf(name));
    const moves = $derived([
        {
            offset: -1 as const,
            text: t('table.layout.move_up', { label }),
            icon: ArrowUpIcon,
            disabled: place <= 0,
        },
        {
            offset: 1 as const,
            text: t('table.layout.move_down', { label }),
            icon: ArrowDownIcon,
            disabled: place < 0 || place === group.length - 1,
        },
    ]);
</script>

<Popover>
    <Tooltip type="label">
        <TooltipTrigger>
            {#snippet render(tip)}
                <PopoverTrigger {...tip.props}>
                    {#snippet render({ props })}
                        <Button variant="ghost" size="icon-xs" {...props}>
                            <EllipsisVerticalIcon aria-hidden="true" />
                        </Button>
                    {/snippet}
                </PopoverTrigger>
            {/snippet}
        </TooltipTrigger>
        <TooltipContent>{t('table.layout.options', { label })}</TooltipContent>
    </Tooltip>
    <PopoverContent class="w-60 gap-3 p-3" align="end" aria-label={label}>
        <WidthField {width} label={t('table.layout.width', { label })} {onWidth} />
        <div class="flex flex-col gap-2">
            {#each moves as move (move.offset)}
                <Button
                    class="justify-start"
                    variant="outline"
                    size="sm"
                    focusableWhenDisabled
                    disabled={move.disabled}
                    onclick={() => onMove(move.offset)}
                >
                    <move.icon aria-hidden="true" />
                    <span class="truncate">{move.text}</span>
                </Button>
            {/each}
        </div>
    </PopoverContent>
</Popover>
