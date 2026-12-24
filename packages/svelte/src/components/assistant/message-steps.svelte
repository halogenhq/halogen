<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A screen's parts bring the table's, the chart's and the record's code, which only a screen loads.
    const ScreenOutput = lazyPart(() => import('@/components/screens/screen-output.svelte'), 'ScreenOutput');
</script>

<script lang="ts">
    import type { ToolMessagePart } from '@halogenhq/core';
    import Suspense from '@/components/suspense.svelte';
    import { Trace } from '@/components/ui/trace';
    import AnsweredLine from './answered-line.svelte';
    import MessageStep from './message-step.svelte';

    // Calls that follow each other, each under the user's answer to it, and the screen that the last one shows.
    let {
        calls,
        running,
        conversation,
        conversationsUrl,
    }: { calls: ToolMessagePart[]; running: boolean; conversation?: string; conversationsUrl: string } = $props();

    const isAnswered = (call: ToolMessagePart) => call.approval?.approved !== undefined;
    const lines: (ReturnType<typeof AnsweredLine> | null)[] = $state([]);
    // The line of the user's answer to `call`.
    export function answered(call: string): HTMLElement | null {
        const index = calls.findIndex(({ toolCallId }) => toolCallId === call);
        return lines[index]?.element() ?? null;
    }

    const shown = $derived.by(() => {
        const call = calls.at(-1);
        return call?.output && 'screen' in call.output
            ? { view: call.output.screen, toolCall: call.toolCallId }
            : undefined;
    });
</script>

<Trace>
    {#each calls as call, index (call.toolCallId)}
        {#if isAnswered(call)}
            <AnsweredLine bind:this={lines[index]} approval={call.approval!} />
        {/if}
        <MessageStep part={call} {running} {conversation} {conversationsUrl} />
    {/each}
</Trace>
{#if conversation && shown}
    <Suspense><ScreenOutput {...shown} {conversation} /></Suspense>
{/if}
