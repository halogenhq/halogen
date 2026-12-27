// Lucide's drawings (ISC), as `lucide-static` names them, since a plugin's element has no icon of the panel to draw.
const PATHS = {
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
