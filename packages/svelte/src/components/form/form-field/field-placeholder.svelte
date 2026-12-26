<script lang="ts">
    import type { FieldComponent } from '@halogenhq/core';
    import { FieldHeading } from '@/components/fields/field-label';
    import { ControlPlaceholder } from '@/components/form/field-placeholder';
    import { Field } from '@/components/ui/field';

    let { component, id }: { component: FieldComponent; id: string } = $props();
</script>

<Field>
    <FieldHeading {id} {component} />
    <ControlPlaceholder />
</Field>
