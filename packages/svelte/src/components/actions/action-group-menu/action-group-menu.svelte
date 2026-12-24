<script lang="ts">
    import { actionsOf } from '@halogenhq/core/action-run';
    import ActionButtonGroup from './action-button-group.svelte';
    import type { ActionGroupMenuProps } from './context';
    import GroupMenu from './group-menu.svelte';

    let props: ActionGroupMenuProps = $props();
</script>

{#if actionsOf(props.group.group).some((action) => props.states[action.name])}
    {#if props.group.buttonGroup}<ActionButtonGroup {...props} />{:else}<GroupMenu {...props} />{/if}
{/if}
