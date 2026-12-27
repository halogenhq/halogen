<script lang="ts">
    import type { ConversationMessageWrite, MessageStatus } from '@halogenhq/core';
    import { MESSAGE_LIMIT } from '@halogenhq/core/assistant';
    import {
        contextOfferId,
        contextOffers,
        isShared,
        shareContext,
        subscribeToContextOffers,
        takeQuestions,
    } from '@halogenhq/core/assistant-context';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import CheckIcon from '@lucide/svelte/icons/check';
    import SquareIcon from '@lucide/svelte/icons/square';
    import { onMount } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { FieldError } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
    import { Toggle } from '@/components/ui/toggle';
    import { useTranslator } from '@/lib/i18n';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    // Enter sends, but never while an input method composes a letter, and Shift+Enter breaks the line. Escape gives the
    // focus back to the page beside the panel, and over the page closes it. The chips say what goes with the message: the
    // page's own reference, on until the user takes it off, and a selection or a form, off until the user turns it on.
    let {
        status,
        reading,
        onSend,
        onStop,
    }: {
        status?: MessageStatus;
        reading: boolean;
        onSend: (text: string, context: ConversationMessageWrite['context']) => void;
        onStop: () => void;
    } = $props();

    const t = useTranslator();
    let box: HTMLElement | null = null;
    function hold(element: HTMLElement) {
        box = element;
        return () => (box = null);
    }
    export const focus = () => box?.focus();

    let text = $state('');
    onMount(() => takeQuestions((question) => (text = question)));
    const tooLong = $props.id();
    const offers = useSnapshot({ subscribe: subscribeToContextOffers, getSnapshot: contextOffers }, (all) =>
        all.map((offer) => ({ offer, id: contextOfferId(offer), isOn: isShared(offer) })),
    );
    const working = $derived(reading || status === 'running');
    const over = $derived(text.length - MESSAGE_LIMIT);
    const canSend = $derived(text.trim() !== '' && over <= 0 && !working);

    function send() {
        if (!canSend) return;
        const shared = offers.current.filter(({ isOn }) => isOn).flatMap(({ offer }) => offer.read() ?? []);
        onSend(text, shared.slice(0, 10) as ConversationMessageWrite['context']);
        text = '';
    }
    function submit(event: SubmitEvent) {
        event.preventDefault();
        send();
    }
    function keys(event: KeyboardEvent) {
        const target = event.currentTarget as HTMLElement;
        if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
            event.preventDefault();
            send();
        } else if (event.key === 'Escape' && !target.closest('[role="dialog"]')) {
            event.preventDefault();
            document.getElementById('halogen-content')?.focus();
        }
    }
</script>

<form class="flex flex-col gap-2 border-t p-4" onsubmit={submit}>
    {#if offers.current.length > 0}
        <div class="flex flex-wrap gap-1" role="group" aria-label={t('assistant.sharing')}>
            {#each offers.current as { offer, id, isOn } (id)}
                <Toggle
                    size="sm"
                    variant={isOn ? 'default' : 'outline'}
                    bind:pressed={() => isOn, (pressed) => shareContext(offer, pressed ?? false)}
                >
                    {#if isOn}
                        <CheckIcon aria-hidden="true" data-icon="inline-start" />
                    {/if}{offer.label}
                </Toggle>
            {/each}
        </div>
    {/if}
    <InputGroup>
        <InputGroupTextarea
            class="max-h-40 min-h-11 py-3 pointer-coarse:min-h-14 pointer-coarse:py-4"
            {@attach hold}
            bind:value={text}
            aria-label={t('assistant.composer.label')}
            placeholder={t('assistant.composer.placeholder')}
            enterkeyhint="send"
            rows={1}
            aria-invalid={over > 0 || undefined}
            aria-describedby={over > 0 ? tooLong : undefined}
            onkeydown={keys}
        />
        <InputGroupAddon class="self-end pe-1.5 has-[>button]:me-0" align="inline-end">
            <!-- Stop turns into Send as the answer ends, and keeps the focus. The registry fades a button by its
                native attribute, which stays off while it keeps the focus. -->
            <Button
                class={working ? undefined : 'data-disabled:opacity-50'}
                type={working ? 'button' : 'submit'}
                size="icon"
                variant={working ? 'outline' : 'default'}
                aria-label={t(working ? 'assistant.stop' : 'assistant.send')}
                disabled={!working && !canSend}
                focusableWhenDisabled={!working}
                onclick={working ? onStop : undefined}
            >
                {#if working}
                    <SquareIcon aria-hidden="true" />
                {:else}
                    <ArrowUpIcon aria-hidden="true" />
                {/if}
            </Button>
        </InputGroupAddon>
    </InputGroup>
    {#if over > 0}
        <FieldError id={tooLong} role={undefined}>{t('assistant.too_long', { count: over })}</FieldError>
    {/if}
</form>
