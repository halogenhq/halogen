<script lang="ts">
    import type { ActivityIndexProps } from '@halogenhq/core';
    import { EXPORT_ACTIONS, EXPORT_STATES } from '@halogenhq/core/activity';
    import { usePage } from '@inertiajs/svelte';
    import { ResourceHeaderActions } from '@/components/actions/header-actions';

    // The button in the Activity page's header.
    const page = usePage<Pick<ActivityIndexProps, 'resource'>>();
</script>

<ResourceHeaderActions resource={page.props.resource} actions={EXPORT_ACTIONS} states={EXPORT_STATES} deepLinks />
