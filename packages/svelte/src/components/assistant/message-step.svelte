<script lang="ts">
    import type { Action, ToolMessagePart } from '@halogenhq/core';
    import { argumentRows, stepLine, toolCall } from '@halogenhq/core/assistant';
    import { Link } from '@inertiajs/svelte';
    import CheckIcon from '@lucide/svelte/icons/check';
    import CircleSlashIcon from '@lucide/svelte/icons/circle-slash';
    import Undo2Icon from '@lucide/svelte/icons/undo-2';
    import XIcon from '@lucide/svelte/icons/x';
    import { announce } from '@ui-sdk/core';
    import { untrack } from 'svelte';
    import Pairs from '@/components/assistant/pairs.svelte';
    import NotificationActions from '@/components/notification-actions.svelte';
    import Spinner from '@/components/patterns/spinner.svelte';
    import { TraceCollapsible, TraceCollapsibleContent, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import LineTrigger from './line-trigger.svelte';
    import StepJson from './step-json.svelte';
    import { useUndoIsOpen } from './use-undo-is-open.svelte';

    // One line on what a call did, with the Undo of an action that offers one. Once the call ends, the line opens to the
    // records that it read or wrote, its arguments as rows, then as JSON, and what the AI provider received.
    let {
        part,
        running,
        conversation,
        conversationsUrl,
    }: {
        part: ToolMessagePart;
        // Whether the message's run still works. A call that it left behind works no more.
        running: boolean;
        conversation?: string;
        conversationsUrl: string;
    } = $props();

    const t = useTranslator();
    const panel = usePanel();
    const error = $props.id();
    let trigger: HTMLElement | null = null;
    function hold(element: HTMLElement) {
        trigger = element;
        return () => (trigger = null);
    }
    let sent = $state<string | null>(null);
    // Undo leaves with its press, and comes back when the server failed and kept it.
    let pressed = $state(false);

    const output = $derived(part.output);
    const summary = $derived(output && 'summary' in output ? output : undefined);
    const undo = $derived(summary?.undo?.action);
    const undoIsOpen = useUndoIsOpen(() => summary);
    const actions = $derived(
        summary?.notification?.actions?.filter((action) => action.name !== undo || (undoIsOpen.current && !pressed)) ??
            [],
    );
    // A done step says what it did, as "Read 8 posts", and a screen's own title heads its card below.
    const text = $derived.by(() => {
        const did =
            summary?.summary ||
            (output && 'screen' in output && t('assistant.did.showed')) ||
            part.title ||
            part.toolName;
        return stepLine(t, did, summary?.undone);
    });
    let wasUndone = untrack(() => !!summary?.undone);
    $effect(() => {
        const isUndone = !!summary?.undone;
        if (isUndone && !wasUndone) untrack(() => announce(text));
        wasUndone = isUndone;
    });

    const failed = $derived(part.state === 'output-error');
    const working = $derived(
        running &&
            (part.state === 'input-available' ||
                (part.state === 'approval-responded' && part.approval?.approved !== false)),
    );
    const StepIcon = $derived.by(() => {
        if (working) return Spinner;
        if (failed) return XIcon;
        if (part.state !== 'output-available') return CircleSlashIcon;
        return (summary?.undone?.restored ?? 0) > 0 ? Undo2Icon : CheckIcon;
    });

    const rows = $derived(
        argumentRows(part.input).map(({ name, value }) => ({ name, label: name, value: value || t('values.empty') })),
    );

    function opened(open: boolean) {
        if (!open || sent !== null || !conversation) return;
        toolCall(conversationsUrl, conversation, part.toolCallId).then(
            (call) => (sent = JSON.stringify(call.result, null, 2)),
            () => {},
        );
    }
    function act(action: Action, _event: MouseEvent, run?: () => void) {
        // Its step takes the focus that Undo had.
        if (action.name === undo) {
            trigger?.focus();
            pressed = true;
        }
        run?.();
    }
    function refused(action: Action) {
        if (action.name === undo) pressed = false;
    }
</script>

{#snippet line()}
    <TraceLine status={working ? 'running' : failed ? 'error' : undefined}>
        <TraceIcon><StepIcon /></TraceIcon>
        <TraceTitle class="whitespace-normal">{text}</TraceTitle>
    </TraceLine>
{/snippet}

{#if working}
    {@render line()}
{:else}
    <TraceCollapsible onOpenChange={opened}>
        <LineTrigger {@attach hold} aria-describedby={failed ? error : undefined}>{@render line()}</LineTrigger>
        <!-- The error describes the line rather than running on in its name. -->
        {#if failed}
            <span class="sr-only" id={error}>{part.errorText}</span>
        {/if}
        {#if actions.length > 0}
            <div class="flex flex-wrap items-center gap-3 ps-6">
                <NotificationActions {actions} panelPath={panel.current.path} onAction={act} onFailure={refused} />
            </div>
        {/if}
        <TraceCollapsibleContent class="flex flex-col gap-3">
            {#if part.errorText}
                <p>{part.errorText}</p>
            {/if}
            {#if summary?.records && summary.records.length > 0}
                <ul class="flex flex-col">
                    <!-- Each line is a target's height, since the links stack. -->
                    {#each summary.records as record, index (index)}
                        <li class="flex min-h-6 items-center pointer-coarse:min-h-11">
                            {#if record.url}
                                <Link class="underline underline-offset-4" href={record.url}>{record.title}</Link>
                            {:else}
                                {record.title}
                            {/if}
                        </li>
                    {/each}
                </ul>
            {/if}
            {#if output && 'suggestions' in output}
                <p>{t('assistant.suggested', { count: output.suggestions.length })}</p>
            {/if}
            {#if rows.length > 0}
                <Pairs pairs={rows} />
            {/if}
            <StepJson title={t('assistant.step.json')} value={JSON.stringify(part.input, null, 2)} />
            {#if sent !== null}
                <StepJson title={t('assistant.step.sent')} value={sent} />
            {/if}
        </TraceCollapsibleContent>
    </TraceCollapsible>
{/if}
