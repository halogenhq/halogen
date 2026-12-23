import type { RecordPeek } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';
import { FileProps } from '@/components/files/file-refresh';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// What each URL answered since the page's last response, so that a card that opens again asks nothing.
const answers = new Map<string, Promise<RecordPeek>>();

router.on('success', () => answers.clear());

function read(url: string) {
    let answer = answers.get(url);
    if (!answer) {
        answer = getJson<RecordPeek>(url);
        answers.set(url, answer);
        answer.catch(() => answers.delete(url));
    }
    return answer;
}

export function PeekCard({ url, loading }: { url: string; loading: ReactNode }) {
    const t = useTranslator();
    const [shown, setShown] = useState<{ url: string; peek?: RecordPeek }>();
    useEffect(() => {
        let mounted = true;
        read(url).then(
            (peek) => mounted && setShown({ url, peek }),
            () => mounted && setShown({ url }),
        );
        return () => {
            mounted = false;
        };
    }, [url]);
    if (shown?.url !== url) return loading;
    if (!shown.peek) {
        return (
            <p role="alert" className="text-sm text-muted-foreground">
                {t('peek.failed')}
            </p>
        );
    }
    const { infolist, states } = shown.peek;
    return (
        <FileProps value={null}>
            <InfolistRenderer infolist={infolist} record={states.values} entryUrls={states.urls} />
        </FileProps>
    );
}
