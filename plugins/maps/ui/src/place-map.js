import { circleMarker, Control, DomEvent, map as leafletMap, tileLayer } from 'leaflet/dist/leaflet-src.esm.js';
import { icon } from './icons.js';

/**
 * @typedef {import('../resources/js/halogen/maps-picker.schema').MapSettings} Settings
 * @typedef {{ lat: number, lng: number }} Place
 */

const BUTTON =
    'flex size-8 cursor-pointer items-center justify-center rounded-lg border border-border bg-background text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring pointer-coarse:size-9';

// Without a center, a map that has no place shows the world.
const WORLD = { center: [20, 0], zoom: 1 };

// A typed coordinate passes through other places on its way, whose tiles nobody asked for.
const TYPING = 400;

/** @param {unknown} value A number, or the text of an input or of the page's address. */
function degrees(value) {
    const number = typeof value === 'string' && value.trim() !== '' ? Number(value) : value;
    return typeof number === 'number' && Number.isFinite(number) ? number : null;
}

/**
 * The place of two coordinates, or null while one is missing or outside the world.
 *
 * @returns {Place | null}
 */
export function placeOf(latitude, longitude) {
    const [lat, lng] = [degrees(latitude), degrees(longitude)];
    return lat === null || lng === null || Math.abs(lat) > 90 || Math.abs(lng) > 180 ? null : { lat, lng };
}

// Six decimals are about ten centimeters.
const round = (number) => Math.round(number * 1e6) / 1e6;

/** A map with at most one pin. */
export class PlaceMap {
    #map;
    #settings;
    #place = null;
    #typing;
    #resize;
    #pin = circleMarker([0, 0], { className: 'halogen-maps-pin', radius: 8, weight: 2, interactive: false });

    /**
     * @param {HTMLElement} container
     * @param {Settings} settings
     * @param {Place | null} place
     * @param {((place: Place) => void) | undefined} onPick What a click does with its place. Without it, the map shows one.
     */
    constructor(container, settings, place, onPick) {
        this.#settings = settings;
        const { labels, tiles } = settings;
        const isStill = matchMedia('(prefers-reduced-motion: reduce)').matches;
        const map = leafletMap(container, {
            attributionControl: false,
            zoomControl: false,
            zoomAnimation: !isStill,
            fadeAnimation: !isStill,
            inertia: !isStill,
            // One finger scrolls the page past the map, and two move the map.
            dragging: !matchMedia('(pointer: coarse)').matches,
            // The wheel scrolls the page too, until the user works in the map.
            scrollWheelZoom: false,
        });
        this.#map = map;
        this.#place = place;
        container.addEventListener('focusin', () => map.scrollWheelZoom.enable());
        container.addEventListener('focusout', () => map.scrollWheelZoom.disable());

        const credit = new Control.Attribution({ prefix: false }).addTo(map);
        const layer = tileLayer(tiles.url, {
            attribution: tiles.attribution,
            maxZoom: 19,
            // OpenStreetMap refuses a page that doesn't say where it is, whatever the panel's own policy.
            referrerPolicy: 'strict-origin-when-cross-origin',
        });
        const notice = this.#notice(container);
        let isDrawn = false;
        layer.on('tileload', () => {
            isDrawn = true;
            notice.textContent = '';
        });
        layer.on('tileerror', () => {
            if (!isDrawn) notice.textContent = labels.failed;
        });
        layer.addTo(map);
        // A credit's link would leave an unsaved form.
        for (const link of credit.getContainer().querySelectorAll('a')) link.target = '_blank';

        this.#addControls(isStill, onPick);
        if (onPick) {
            container.classList.add('halogen-maps-picks');
            map.on('click', ({ latlng }) => this.#pick(latlng, onPick));
        }

        if (place) this.#pin.setLatLng(place).addTo(map);
        this.#look(place);
        this.#resize = new ResizeObserver(() => map.invalidateSize());
        this.#resize.observe(container);
    }

    /** @param {Place | null} place */
    show(place) {
        const last = this.#place;
        if (last?.lat === place?.lat && last?.lng === place?.lng) return;
        this.#place = place;
        clearTimeout(this.#typing);
        if (!place) {
            this.#pin.remove();
            return;
        }
        this.#pin.setLatLng(place).addTo(this.#map);
        if (this.#map.getBounds().contains(place)) return;
        this.#typing = setTimeout(() => {
            if (last) this.#map.panTo(place);
            else this.#look(place);
        }, TYPING);
    }

    remove() {
        clearTimeout(this.#typing);
        this.#resize.disconnect();
        this.#map.remove();
    }

    #look(place) {
        const { center, zoom } = this.#settings;
        const world = !place && !center;
        this.#map.setView(place ?? center ?? WORLD.center, world ? WORLD.zoom : zoom);
    }

    #pick(latlng, onPick) {
        const { lat, lng } = latlng.wrap();
        onPick({ lat: round(lat), lng: round(lng) });
    }

    #notice(container) {
        const notice = container.appendChild(document.createElement('p'));
        notice.className =
            'absolute inset-x-2 bottom-8 z-1000 mx-auto w-fit rounded-md bg-background px-2 py-1 text-xs text-foreground empty:hidden';
        notice.setAttribute('role', 'status');
        return notice;
    }

    #addControls(isStill, onPick) {
        const map = this.#map;
        const { labels } = this.#settings;
        const animate = !isStill;
        const move = (x, y) => () => {
            const size = map.getSize();
            map.panBy([(x * size.x) / 4, (y * size.y) / 4], { animate });
        };
        const zoom = this.#group('topleft', 'flex flex-col gap-1');
        zoom.append(
            this.#button('plus', labels.zoomIn, () => map.zoomIn(1, { animate })),
            this.#button('minus', labels.zoomOut, () => map.zoomOut(1, { animate })),
        );
        if (!onPick) return;
        // For whoever can neither drag the map nor use its arrow keys.
        const pad = this.#group('topright', 'grid grid-cols-3 gap-1');
        for (const [button, place] of [
            [this.#button('chevron-up', labels.up, move(0, -1)), 'col-start-2'],
            [this.#button('chevron-left', labels.left, move(-1, 0)), 'col-start-1 row-start-2'],
            [this.#button('map-pin', labels.pin, () => this.#pick(map.getCenter(), onPick)), 'col-start-2 row-start-2'],
            [this.#button('chevron-right', labels.right, move(1, 0)), 'col-start-3 row-start-2'],
            [this.#button('chevron-down', labels.down, move(0, 1)), 'col-start-2 row-start-3'],
        ]) {
            button.classList.add(...place.split(' '));
            pad.append(button);
        }
    }

    #group(position, className) {
        const element = document.createElement('div');
        element.className = className;
        DomEvent.disableClickPropagation(element);
        const Group = Control.extend({ onAdd: () => element });
        new Group({ position }).addTo(this.#map);
        return element;
    }

    #button(drawing, label, onClick) {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = BUTTON;
        button.title = label;
        button.setAttribute('aria-label', label);
        button.append(icon(drawing));
        button.addEventListener('click', onClick);
        return button;
    }
}
