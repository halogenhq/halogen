<script lang="ts">
    import type { ResourcesCreateProps, WithOnceProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { ResourceHeaderActions } from '@/components/actions/header-actions';

    type Props = WithOnceProps<ResourcesCreateProps, 'resource'>;

    // The header's actions of a resource's create page.
    const page = usePage<Pick<Props, 'resource' | 'headerActions' | 'actionStates'>>();
</script>

<ResourceHeaderActions
    resource={page.props.resource}
    actions={page.props.headerActions}
    states={page.props.actionStates}
    deepLinks
    choice="outlined"
/>
