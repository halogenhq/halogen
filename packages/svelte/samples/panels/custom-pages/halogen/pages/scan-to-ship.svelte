<script module lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';
    import type { ScanToShipProps } from '../scan-to-ship.schema';

    export const layout = ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    });
</script>

<script lang="ts">
    import { endSession, errorMessage, isUnauthenticated, requestJson } from '@halogenhq/core';
    import { Button, Input, toast } from '@halogenhq/svelte';
    import { router } from '@inertiajs/svelte';

    let { props }: CustomPageProps<ScanToShipProps> = $props();
    let number = $state('');

    async function ship(event: SubmitEvent) {
        event.preventDefault();
        try {
            const { message } = await requestJson<{ message: string }>({
                method: 'post',
                url: props.shipUrl,
                data: { number },
            });
            number = '';
            void toast({ status: 'success', title: message });
            router.reload({ only: ['props'] });
        } catch (failure) {
            if (isUnauthenticated(failure)) return endSession(failure);
            void toast({ status: 'danger', title: errorMessage(failure) ?? 'The order didn’t ship. Scan it again.' });
        }
    }
</script>

<form class="flex gap-2" onsubmit={ship}>
    <Input
        aria-label="Order number"
        autofocus
        value={number}
        oninput={(event) => (number = event.currentTarget.value)}
    />
    <Button type="submit">Ship</Button>
</form>
<ul>
    {#each props.shipped as order (order.number)}
        <li>{order.number}</li>
    {/each}
</ul>
