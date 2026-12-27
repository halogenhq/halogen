import type { AssistantPanel } from '@halogenhq/core';
import { draftQuestion } from '@halogenhq/core/assistant-context';
import { MessageSquareTextIcon } from 'lucide-react';
import { useCallback, useEffect, useRef } from 'react';
import { usePageOffer } from '@/components/assistant/page-offer';
import { useIsSidePanelOpen, useSidePanel } from '@/components/patterns/side-panel';
import { NameTip } from '@/components/patterns/tip';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { availableKeys, useKeyBindings } from '@/hooks/use-key-bindings';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// The assistant's code, which a control starts as the pointer presses it or the focus reaches it.
const load = () => import('@/components/assistant/assistant');
const Assistant = lazyExport(load, 'Assistant');

type Owner = { toggle: () => void; reach: () => void; ask: () => void };

const owners = new Set<Owner>();

// Opens the assistant beside the page, or closes it, as the top bar's button does.
export function toggleAssistant(): void {
    void load();
    owners.forEach((owner) => owner.toggle());
}

// Opens the assistant, gives its composer the focus when the focus is elsewhere, or closes it when the focus is in it,
// as its shortcut does. The command palette's item, which gives the focus back to the page first, never closes it.
export function reachAssistant(): void {
    void load();
    owners.forEach((owner) => owner.reach());
}

// Opens the assistant with the question in its composer, for the user to send.
export function askInAssistant(question: string): void {
    void load();
    draftQuestion(question);
    owners.forEach((owner) => owner.ask());
}

const keysOf = (assistant: AssistantPanel) => assistant.keyBindings ?? 'mod+j';

// The assistant's place in the persistent layout, its shortcut and what the page offers to share. A panel without an
// assistant, or a user who may not open it, has none of them.
export function AssistantOwner() {
    const { assistant } = usePanel();
    return assistant ? <Owner keys={keysOf(assistant)} description={assistant.description} /> : null;
}

function Owner({ keys, description }: { keys: string; description?: string }) {
    const t = useTranslator();
    const side = useSidePanel('assistant', { title: t('assistant.title'), description });
    const { open, close, isOpen, hasFocus } = side;
    // The assistant's code may still be on its way as the shortcut asks for the composer, which then takes the focus as
    // it shows, unless the panel closes first.
    const composer = useRef<HTMLTextAreaElement | null>(null);
    const focusOnShow = useRef(false);
    const composerRef = useCallback((box: HTMLTextAreaElement | null) => {
        composer.current = box;
        if (box && focusOnShow.current) {
            focusOnShow.current = false;
            box.focus();
        }
    }, []);
    useEffect(() => {
        if (!isOpen) focusOnShow.current = false;
        const owner = {
            toggle: isOpen ? close : open,
            reach: () => {
                if (!isOpen) open();
                else if (hasFocus()) close();
                else if (composer.current) composer.current.focus();
                else focusOnShow.current = true;
            },
            ask: () => {
                focusOnShow.current = !isOpen;
                if (isOpen) composer.current?.focus();
                else open();
            },
        };
        owners.add(owner);
        return () => void owners.delete(owner);
    }, [isOpen, open, close, hasFocus]);
    useKeyBindings([{ id: 'halogen:assistant', label: t('assistant.open'), keys, isPanel: true, run: reachAssistant }]);
    usePageOffer();
    return side.portal(
        <Suspense>
            <Assistant tools={side.tools} composer={composerRef} />
        </Suspense>,
    );
}

// The top bar's button, which alone of the assistant loads with a page.
export function AssistantButton() {
    const t = useTranslator();
    const { assistant } = usePanel();
    const isOpen = useIsSidePanelOpen('assistant');
    if (!assistant) return null;
    return (
        <NameTip
            name={t('assistant.open')}
            keys={availableKeys(keysOf(assistant)) || undefined}
            container={body}
            render={
                <Button
                    variant="ghost"
                    size="icon-sm"
                    // The narrowest bar keeps its room for the link back: the command palette has the assistant.
                    className="pointer-coarse:max-xs:hidden"
                    aria-expanded={isOpen}
                    onClick={toggleAssistant}
                    onPointerDown={() => void load()}
                    onFocus={() => void load()}
                />
            }
        >
            <MessageSquareTextIcon aria-hidden="true" />
        </NameTip>
    );
}
