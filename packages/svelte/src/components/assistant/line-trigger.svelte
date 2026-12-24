<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { TraceCollapsibleTrigger } from '@/components/ui/trace';

    let props: ComponentProps<typeof TraceCollapsibleTrigger> = $props();
</script>

<TraceCollapsibleTrigger class="min-h-6 rtl:not-aria-expanded:*:data-[slot=trace-icon]:-scale-x-100" {...props} />
