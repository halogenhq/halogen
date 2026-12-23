import type { FileDetails } from '@halogenhq/core';
import { expiresSoon } from '@halogenhq/core/files';
import { useEffect, useRef, useState, type ComponentProps, type MouseEvent } from 'react';
import { useFileRefresh } from '@/components/files/file-refresh';

// Downloads `file`, after a refresh of the page's files when its link has expired.
export function DownloadLink({ file, ...props }: { file: FileDetails } & Omit<ComponentProps<'a'>, 'onClick'>) {
    const refresh = useFileRefresh();
    const held = useRef<HTMLAnchorElement>(null);
    const [refreshed, setRefreshed] = useState(0);
    // The click that follows a refresh goes through, whatever the browser's clock says of the link.
    const passes = useRef(false);
    useEffect(() => {
        if (!refreshed) return;
        passes.current = true;
        held.current?.click();
        passes.current = false;
    }, [refreshed]);

    const follow = (event: MouseEvent<HTMLAnchorElement>) => {
        if (passes.current || !refresh || !expiresSoon(file)) return;
        event.preventDefault();
        held.current = event.currentTarget;
        void refresh().then(() => setRefreshed((count) => count + 1));
    };
    return (
        // oxlint-disable-next-line jsx-a11y/anchor-has-content -- the caller's
        <a {...props} href={file.downloadUrl} download={file.name} onClick={follow} />
    );
}
