// The `MapsEntry` entry: a map of the record's place, over the link that names it as text.
import { PlaceMap, placeOf } from './place-map.js';

/**
 * @typedef {import('../resources/js/halogen/maps-entry.schema').MapsEntryProps} Props
 * @typedef {import('../resources/js/halogen/maps-entry.schema').MapsEntryValue} Value
 */
class MapsEntry extends HTMLElement {
    #canvas = document.createElement('div');
    /** @type {Props | undefined} */
    #props;
    /** @type {Value | null} */
    #value = null;
    #map;

    constructor() {
        super();
        this.#canvas.className = 'halogen-maps-canvas';
        this.#canvas.setAttribute('role', 'region');
    }

    set props(props) {
        if (JSON.stringify(props) === JSON.stringify(this.#props)) return;
        this.#props = props;
        this.#draw();
    }

    set value(value) {
        if (JSON.stringify(value) === JSON.stringify(this.#value)) return;
        this.#value = value;
        this.#draw();
    }

    connectedCallback() {
        this.#draw();
    }

    disconnectedCallback() {
        this.#clear();
    }

    #clear() {
        this.#map?.remove();
        this.#map = undefined;
        this.#canvas.replaceChildren();
    }

    #draw() {
        if (!this.isConnected || !this.#props) return;
        this.#clear();
        const place = placeOf(this.#value?.lat, this.#value?.lng);
        if (!place) {
            const empty = document.createElement('span');
            empty.className = 'text-muted-foreground';
            empty.textContent = this.#props.none;
            this.replaceChildren(empty);
            return;
        }
        const link = document.createElement('a');
        link.className = 'relative hit-area w-fit underline underline-offset-4';
        link.href = this.#props.link.replaceAll('{lat}', place.lat).replaceAll('{lng}', place.lng);
        link.target = '_blank';
        link.rel = 'noreferrer';
        link.dir = 'ltr';
        link.textContent = `${place.lat}, ${place.lng}`;
        this.#canvas.setAttribute('aria-label', this.#props.map.labels.map);
        this.replaceChildren(this.#canvas, link);
        this.#map = new PlaceMap(this.#canvas, this.#props.map, place);
    }
}

customElements.define('maps-entry', MapsEntry);
