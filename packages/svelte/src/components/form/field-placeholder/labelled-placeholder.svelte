<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';

    // A control's that draws its label inside its box.
    let { label }: { label: string } = $props();
</script>

<Skeleton class="flex h-8 items-center rounded-lg ps-2 pe-37 text-sm font-medium whitespace-nowrap">{label}</Skeleton>
