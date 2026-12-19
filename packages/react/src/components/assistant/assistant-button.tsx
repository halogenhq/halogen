import { MessageSquareTextIcon } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { usePageOffer } from '@/components/assistant/page-offer';
import { useIsSidePanelOpen, useSidePanel } from '@/components/patterns/side-panel';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// The assistant's code, which a control starts as the pointer presses it or the focus reaches it.
const load = () => import('@/components/assistant/assistant');
const Assistant = lazyExport(load, 'Assistant');

type Owner = { toggle: () => void; reach: () => void };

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

// The assistant's place in the persistent layout, its shortcut and what the page offers to share. A panel without an
// assistant, or a user who may not open it, has none of them.
export function AssistantOwner() {
    const { assistant } = usePanel();
    return assistant ? <Owner keys={assistant.keyBindings ?? 'mod+j'} description={assistant.description} /> : null;
}

function Owner({ keys, description }: { keys: string; description?: string }) {
    const t = useTranslator();
    const side = useSidePanel('assistant', { title: t('assistant.title'), description });
    const { open, close, isOpen, hasFocus } = side;
    const composer = useRef<HTMLTextAreaElement>(null);
    useEffect(() => {
        const owner = {
            toggle: isOpen ? close : open,
            reach: () => {
                if (!isOpen) open();
                else if (hasFocus()) close();
                else composer.current?.focus();
            },
        };
        owners.add(owner);
        return () => void owners.delete(owner);
    }, [isOpen, open, close, hasFocus]);
    useKeyBindings([{ id: 'halogen:assistant', label: t('assistant.open'), keys, isPanel: true, run: reachAssistant }]);
    usePageOffer();
    return side.portal(
        <Suspense>
            <Assistant tools={side.tools} composer={composer} />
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
        <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t('assistant.open')}
            aria-expanded={isOpen}
            onClick={toggleAssistant}
            onPointerDown={() => void load()}
            onFocus={() => void load()}
        >
            <MessageSquareTextIcon aria-hidden="true" />
        </Button>
    );
}
