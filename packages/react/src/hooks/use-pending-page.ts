import { watchPageVisits } from '@halogenhq/core';
import { useEffect, useState } from 'react';

// The address of the page that a visit is on its way to.
export function usePendingPage(): string | undefined {
    const [url, setUrl] = useState<string>();
    useEffect(() => watchPageVisits(setUrl), []);
    return url;
}
