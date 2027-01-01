<script lang="ts">
    import type { ImageEntry } from '@halogenhq/core';
    import { ImageValue, NARROW_VALUES } from '@/components/columns/image-column';
    import { cn } from '@/lib/cn';

    let { component, value }: { component: ImageEntry; value: unknown } = $props();
</script>

<div class={cn('flex text-sm', NARROW_VALUES)}>
    <ImageValue format={component} {value} size={128} captions placeholder={component.placeholder} />
</div>
