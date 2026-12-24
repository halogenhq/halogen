<script lang="ts">
    import type { ComponentProps, Snippet } from 'svelte';
    import Toast from './toast.svelte';
    import ToastAction from './toast-action.svelte';
    import ToastClose from './toast-close.svelte';
    import ToastContent from './toast-content.svelte';
    import ToastDescription from './toast-description.svelte';
    import ToastIcon from './toast-icon.svelte';
    import ToastRegion from './toast-region.svelte';
    import ToastTitle from './toast-title.svelte';

    let { children: app, ...props }: ComponentProps<typeof ToastRegion> & { children?: Snippet } = $props();
</script>

{@render app?.()}
<ToastRegion {...props}>
    {#snippet children(toast)}
        <Toast>
            <ToastContent>
                <ToastIcon type={toast.type} />
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <ToastTitle />
                    <ToastDescription />
                </div>
                <ToastAction />
                <ToastClose />
            </ToastContent>
        </Toast>
    {/snippet}
</ToastRegion>
