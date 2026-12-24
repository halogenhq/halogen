<script lang="ts">
    import type { ActionGroup } from '@halogenhq/core';
    import { MenuItems, type MenuTarget } from '@/components/actions/action-group-menu';
    import { useTranslator } from '@/lib/i18n';
    import { recordActionRun, type RecordRunProps } from './run';

    // What a menu that a table's rows share shows on the row that opened it.
    let { group, trigger, ...props }: RecordRunProps & { group: ActionGroup; trigger: MenuTarget['trigger'] } =
        $props();
    const t = useTranslator();
    const shown = $derived(recordActionRun(props, t));
</script>

<MenuItems
    items={group.group}
    states={shown.states}
    running={shown.running}
    onRun={(action) => shown.run(action, trigger.current)}
/>
