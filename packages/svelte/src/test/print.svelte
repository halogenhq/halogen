<script module lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';

    export const layout = ({ title }: CustomPageProps<unknown>) => ({
        title,
        breadcrumbs: [{ title: 'Calendar', href: '/admin/calendar' }],
        actions,
    });
</script>

{#snippet actions()}<button type="button">Print</button>{/snippet}

<p>December</p>
