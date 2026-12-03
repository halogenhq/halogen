import { createElement as h } from 'react';

/**
 * The posts by status, inside the panel's layout, which shows the page's title.
 *
 * @param {import('@halogenhq/react').CustomPageProps<import('../../../resources/js/halogen/reports.gen').ReportsProps>} props
 */
export default function Reports({ props }) {
    const total = props.published + props.drafts;
    const card = (label, count) =>
        h(
            'div',
            { className: 'flex flex-col gap-2 rounded-lg border bg-card p-6' },
            h('span', { className: 'text-sm text-muted-foreground' }, label),
            h('span', { className: 'text-2xl font-semibold' }, String(count)),
            h(
                'div',
                { className: 'h-2 rounded-full bg-muted' },
                h('div', {
                    className: 'h-2 rounded-full bg-primary',
                    style: { width: `${total ? (count / total) * 100 : 0}%` },
                }),
            ),
        );
    return h(
        'div',
        { className: 'grid max-w-2xl grid-cols-2 gap-4', 'data-reports': '' },
        card('Published', props.published),
        card('Drafts', props.drafts),
    );
}
