<script lang="ts">
    import { Button, type ButtonProps } from '@/components/patterns/button';

    // While `pending` it is disabled but keeps focus, as UI SDK's Button asks of a form whose submit handler is async.
    let { pending = false, ...props }: ButtonProps = $props();
</script>

<Button type="submit" {pending} {...props} />
