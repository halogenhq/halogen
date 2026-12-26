import { MessageCircleIcon } from 'lucide-react';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// The `DiscussionButton` until its code has loaded, as wide, so that the page's heading keeps its room.
export function DiscussionPlaceholder() {
    const t = useTranslator();
    return (
        <Button variant="outline" size="lg" className="max-sm:min-w-9" disabled>
            <MessageCircleIcon aria-hidden />
            <span className="max-sm:sr-only">{t('discussions.button')}</span>
        </Button>
    );
}
