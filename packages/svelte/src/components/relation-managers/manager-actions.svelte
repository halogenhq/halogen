<script lang="ts">
    import { builtinName, type Action, type ActionItem } from '@halogenhq/core';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { ActionTrigger } from '@/components/actions/action-trigger';
    import { HeaderActionBar } from '@/components/actions/header-actions';
    import { useTranslator } from '@/lib/i18n';

    let {
        items,
        running,
        modelLabel,
        headed,
        onRun,
    }: {
        items: ActionItem[];
        running?: string;
        modelLabel: string;
        // Whether the actions share the row of the manager's heading, rather than its table's toolbar.
        headed: boolean;
        onRun: (action: Action, trigger: HTMLElement | null) => void;
    } = $props();

    const t = useTranslator();
    const create = $derived(items.find((item): item is Action => !('group' in item) && builtinName(item) === 'create'));
    const rest = $derived(items.filter((item) => item !== create));
    const states = $derived(Object.fromEntries(actionsOf(items).map((action) => [action.name, {}])));
    // Under a record, the page's own action is the filled one.
    const first = $derived(
        create && {
            ...create,
            size: create.size ?? 'md',
            color: create.color ?? (headed ? undefined : 'primary'),
            outlined: create.outlined ?? headed,
        },
    );
</script>

{#snippet filled()}
    <ActionTrigger
        action={first!}
        state={{}}
        view="button"
        running={false}
        {modelLabel}
        onRun={(trigger) => onRun(create!, trigger)}
    />
{/snippet}

<HeaderActionBar
    class={
        headed && create
            ? 'max-sm:basis-full sm:flex-1 sm:justify-end'
            : 'min-w-9 flex-1 justify-end pointer-coarse:min-w-11'
    }
    items={rest}
    {states}
    {running}
    choice="none"
    label={t('table.actions.label')}
    {onRun}
    primary={first ? filled : undefined}
/>
