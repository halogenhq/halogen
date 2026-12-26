<script lang="ts">
    import { colorClass, modalWidth } from '@halogenhq/core';
    import { modalText } from '@halogenhq/core/action-items';
    import { postRun } from '@halogenhq/core/action-run';
    import { isTypedCount } from '@halogenhq/core/table';
    import type { ModalProps } from '@/components/actions/action-modal';
    import {
        alignmentOf,
        DescriptionSkeleton,
        ModalIcon,
        optimistically,
    } from '@/components/actions/action-modal-header';
    import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import {
        AlertDialog,
        AlertDialogDescription,
        AlertDialogFooter,
        AlertDialogHeader,
        AlertDialogTitle,
    } from '@/components/ui/alert-dialog';
    import { Field, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';

    // The focus starts on Cancel for a danger action, so that Enter never deletes what the user hasn't read yet.
    let { action, url, slug, options, loaded, open = $bindable(), finalFocus, onClosed }: ModalProps = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const id = $props.id();
    let processing = $state(false);
    let typed = $state('');
    let focused: HTMLElement | null = null;
    const text = $derived(modalText(action, options, t, loaded.modal));
    const alignment = $derived(alignmentOf(action));
    const isCounted = $derived(
        options.countToType === undefined || isTypedCount(typed, options.countToType, locale.current),
    );

    function holdFocused(element: HTMLElement) {
        focused = element;
    }

    function run() {
        if (options.optimistic) return optimistically({ action, url, slug, options, loaded }, () => (open = false), t);
        const { onSuccess } = options;
        postRun(
            action,
            url,
            { slug, t, notify: toast },
            {
                ...options,
                onSuccess: () => {
                    open = false;
                    onSuccess?.();
                },
            },
            { onProcessing: (running) => (processing = running), signal: loaded.signal },
        );
    }

    function change(next: boolean) {
        if (!processing) open = next;
    }

    function completed(next: boolean) {
        if (next) return;
        typed = '';
        onClosed();
    }

    function submitTyped(event: SubmitEvent) {
        event.preventDefault();
        if (isCounted && !processing) run();
    }
</script>

<AlertDialog bind:open={() => open, change} onOpenChangeComplete={completed}>
    <AlertDialogContent
        class={modalWidth(action.modalWidth, 'md')}
        initialFocus={() => focused}
        {finalFocus}
        {...text.description ? {} : { 'aria-describedby': id }}
    >
        <AlertDialogHeader class={alignment.header}>
            <AlertDialogTitle {id} class="leading-snug"><ModalIcon {action} />{text.heading}</AlertDialogTitle>
            {#if text.description}
                <AlertDialogDescription>{text.description}</AlertDialogDescription>
            {:else if loaded.loading}
                <DescriptionSkeleton />
            {/if}
        </AlertDialogHeader>
        {#if options.countToType !== undefined}
            <form onsubmit={submitTyped}>
                <Field>
                    <FieldLabel for={`${id}-typed`}>
                        {t('table.bulk_delete.type_count', {
                            number: new Intl.NumberFormat(locale.current).format(options.countToType),
                        })}
                    </FieldLabel>
                    <Input id={`${id}-typed`} bind:value={typed} class="h-8" inputmode="numeric" autocomplete="off" />
                </Field>
            </form>
        {/if}
        <AlertDialogFooter class={alignment.footer}>
            <AlertDialogCancel disabled={processing} {@attach action.color === 'danger' && holdFocused}>
                {t('actions.cancel')}
            </AlertDialogCancel>
            <AlertDialogAction
                class={action.color ? colorClass(action.color, 'solid') : undefined}
                pending={processing || loaded.loading}
                disabled={!isCounted}
                onclick={run}
                {@attach action.color !== 'danger' && holdFocused}
            >
                {text.submit}
            </AlertDialogAction>
        </AlertDialogFooter>
    </AlertDialogContent>
</AlertDialog>
