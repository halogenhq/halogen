<script lang="ts">
    import { Separator } from '@/components/ui/separator';
    import { cn } from '@/lib/cn';

    // The breadcrumbs' landmark already sets them apart from the toggle, so the line is for the eye alone.
    let { class: className }: { class?: string } = $props();
</script>

<Separator decorative orientation="vertical" class={cn('me-2 h-4 self-center! pointer-coarse:me-0', className)} />
