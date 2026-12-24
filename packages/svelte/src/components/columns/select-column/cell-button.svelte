<script lang="ts">
    import { Button, type ButtonProps } from '@/components/patterns/button';

    // A column of selects would be a column of boxes, so a cell's trigger is a ghost button that starts its text where
    // the cells of the other columns do.
    let props: ButtonProps = $props();
</script>

<Button variant="ghost" {...props} class="-ms-2.75 h-7 w-[calc(100%+--spacing(2.75))] justify-between font-normal" />
