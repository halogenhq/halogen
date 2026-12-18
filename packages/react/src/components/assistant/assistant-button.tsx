import { MessageSquareTextIcon } from 'lucide-react';
import { useEffect } from 'react';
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

const toggles = new Set<() => void>();

// Opens the assistant beside the page, or closes it, as the top bar's button and the command palette do.
export function toggleAssistant(): void {
    void load();
    toggles.forEach((toggle) => toggle());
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
    const { open, close, isOpen } = side;
    const toggle = isOpen ? close : open;
    useEffect(() => {
        toggles.add(toggle);
        return () => void toggles.delete(toggle);
    }, [toggle]);
    useKeyBindings([
        { id: 'halogen:assistant', label: t('assistant.open'), keys, isPanel: true, run: toggleAssistant },
    ]);
    usePageOffer();
    return side.portal(
        <Suspense>
            <Assistant tools={side.tools} />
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
