import { createElement as element } from 'react';

export default function StockAlertsNotice({ props: { count, threshold, url } }) {
    if (count === 0) return null;
    return element(
        'p',
        { className: 'px-4 py-2 text-sm text-muted-foreground' },
        `${count === 1 ? '1 product has' : `${count} products have`} fewer than ${threshold} units. `,
        element('a', { href: url, download: 'low-stock.csv' }, 'Download the list'),
    );
}
