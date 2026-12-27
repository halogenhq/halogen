// Lucide's drawings (ISC), as `lucide-static` names them, since a plugin's element has no icon of the panel to draw.
const PATHS = {
    'chevron-down': ['m6 9 6 6 6-6'],
    'chevron-left': ['m15 18-6-6 6-6'],
    'chevron-right': ['m9 18 6-6-6-6'],
    'chevron-up': ['m18 15-6-6-6 6'],
    'map-pin': [
        'M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0',
        'M9 10a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    ],
    minus: ['M5 12h14'],
    plus: ['M5 12h14', 'M12 5v14'],
};

const SVG = 'http://www.w3.org/2000/svg';

export function icon(name) {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [key, value] of Object.entries({
        viewBox: '0 0 24 24',
        fill: 'none',
        stroke: 'currentColor',
        'stroke-width': '2',
        'stroke-linecap': 'round',
        'stroke-linejoin': 'round',
        'aria-hidden': 'true',
        class: 'size-4 shrink-0',
    })) {
        svg.setAttribute(key, value);
    }
    for (const path of PATHS[name]) svg.appendChild(document.createElementNS(SVG, 'path')).setAttribute('d', path);
    return svg;
}
