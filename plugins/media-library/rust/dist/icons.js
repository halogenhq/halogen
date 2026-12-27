// Lucide's drawings (ISC), as `lucide-static` names them, since a plugin's element has no icon of the panel to draw.
const NODES = {
    'arrow-down': [
        ['path', { d: 'M12 5v14' }],
        ['path', { d: 'm19 12-7 7-7-7' }],
    ],
    'arrow-up': [
        ['path', { d: 'm5 12 7-7 7 7' }],
        ['path', { d: 'M12 19V5' }],
    ],
    crop: [
        ['path', { d: 'M6 2v14a2 2 0 0 0 2 2h14' }],
        ['path', { d: 'M18 22V8a2 2 0 0 0-2-2H2' }],
    ],
    file: [
        [
            'path',
            {
                d: 'M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z',
            },
        ],
        ['path', { d: 'M14 2v5a1 1 0 0 0 1 1h5' }],
    ],
    images: [
        ['path', { d: 'm22 11-1.296-1.296a2.4 2.4 0 0 0-3.408 0L11 16' }],
        ['path', { d: 'M4 8a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2' }],
        ['circle', { cx: '13', cy: '7', r: '1', fill: 'currentColor' }],
        ['rect', { x: '8', y: '2', width: '14', height: '14', rx: '2' }],
    ],
    'grip-vertical': [
        ['circle', { cx: '9', cy: '12', r: '1' }],
        ['circle', { cx: '9', cy: '5', r: '1' }],
        ['circle', { cx: '9', cy: '19', r: '1' }],
        ['circle', { cx: '15', cy: '12', r: '1' }],
        ['circle', { cx: '15', cy: '5', r: '1' }],
        ['circle', { cx: '15', cy: '19', r: '1' }],
    ],
    upload: [
        ['path', { d: 'M12 3v12' }],
        ['path', { d: 'm17 8-5-5-5 5' }],
        ['path', { d: 'M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4' }],
    ],
    x: [
        ['path', { d: 'M18 6 6 18' }],
        ['path', { d: 'm6 6 12 12' }],
    ],
};

const SVG = 'http://www.w3.org/2000/svg';

export function icon(name, className = 'size-4') {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [key, value] of Object.entries({
        viewBox: '0 0 24 24',
        fill: 'none',
        stroke: 'currentColor',
        'stroke-width': '2',
        'stroke-linecap': 'round',
        'stroke-linejoin': 'round',
        'aria-hidden': 'true',
        class: `shrink-0 ${className}`,
    })) {
        svg.setAttribute(key, value);
    }
    for (const [tag, attributes] of NODES[name]) {
        const node = svg.appendChild(document.createElementNS(SVG, tag));
        for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    }
    return svg;
}
