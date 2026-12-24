<script lang="ts">
    import { Button, type ButtonProps } from '@/components/patterns/button';

    let props: ButtonProps = $props();
</script>

<Button variant="ghost" size="icon-sm" class="text-muted-foreground" {...props} />
