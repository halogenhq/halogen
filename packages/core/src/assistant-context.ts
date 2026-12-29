/** @module @internal */

// `@halogenhq/core/assistant-context`: what a page offers to share with a message, which the pages make as they show,
// apart from the shell's entry, and the assistant's composer reads.
import type { FormField } from './components';
import type { EditSuggestions, RecordKey, Resource, SharedContext, SavedScreen } from './contract.gen';
import type { FormValues } from './form-values';
import { isSecret } from './remember';

// What a page offers to share with a message, which the composer shows as a chip.
type ContextOffer = {
    type: SharedContext['type'];
    // What it is of: a resource's slug, and a record's key or a screen's ID. The user's choice to share it holds for
    // these alone.
    resource?: string;
    key?: RecordKey;
    // The chip's words.
    label: string;
    // What the message carries, read as the user sends it, so that it is the page as it is then.
    read: () => SharedContext | undefined;
    // A form's: shows the assistant's suggested values beside its fields.
    suggest?: (suggestions: EditSuggestions['suggestions']) => void;
};

// Where the assistant finds the resource of a page, or nothing for one that isn't open to it, whose pages offer nothing.
// The slug of a nested resource's page is its path, as `meetups/12/agenda-items`, which names its parent's record.
export function sharedPlace({
    slug,
    openToAi,
}: Pick<Resource, 'slug' | 'openToAi'>): { resource: string; parent?: RecordKey } | undefined {
    if (!openToAi) return undefined;
    const segments = slug.split('/');
    if (segments.length < 3) return { resource: slug };
    const [parent, resource] = segments.slice(-2) as [string, string];
    return { resource, parent: decodeURIComponent(parent) };
}

let offers: readonly ContextOffer[] = [];
const listeners = new Set<() => void>();
// What the user turned on or off, by offer, while an offer of the same type, resource and key shows.
const choices = new Map<string, boolean>();

const changed = () => listeners.forEach((listener) => listener());

// An offer's identity, the same for the same form or record whichever page offers it.
export function contextOfferId({ type, resource, key }: Pick<ContextOffer, 'type' | 'resource' | 'key'>): string {
    return JSON.stringify([type, resource ?? null, key === undefined ? null : String(key)]);
}

// A page's record, list or screen, its selection and its form each offer themselves while they show, until the function
// that this returns runs. After a visit the chips describe the new page, and what a sent message shared stays its own.
// The user's choice of an offer goes with its last offer, so another form, or the same one after a visit, starts from
// the default.
export function offerContext(offer: ContextOffer): () => void {
    offers = [...offers, offer];
    changed();
    return () => {
        offers = offers.filter((each) => each !== offer);
        const id = contextOfferId(offer);
        if (!offers.some((each) => contextOfferId(each) === id)) choices.delete(id);
        changed();
    };
}

// The same array until an offer comes or goes, or the user turns one on or off.
export function contextOffers(): readonly ContextOffer[] {
    return offers;
}

// Whether a message shares the offer: the user's choice, or else its type's default.
export function isShared(offer: ContextOffer): boolean {
    return choices.get(contextOfferId(offer)) ?? isSharedByDefault(offer);
}

export function shareContext(offer: ContextOffer, shared: boolean): void {
    choices.set(contextOfferId(offer), shared);
    offers = [...offers];
    changed();
}

export function subscribeToContextOffers(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

let question: string | undefined;
let composer: ((text: string) => void) | undefined;

// Puts a question into the assistant's composer, which may still be on its way.
export function draftQuestion(text: string): void {
    if (composer) composer(text);
    else question = text;
}

// The composer that shows takes the questions, until the function that this returns runs.
export function takeQuestions(take: (text: string) => void): () => void {
    composer = take;
    if (question !== undefined) take(question);
    question = undefined;
    return () => {
        if (composer === take) composer = undefined;
    };
}

const suggested = new Set<string>();

// Gives the suggestions of the call `call` to the form of their record, while it shows. A stream replays its message
// from the start, so a call's go once.
export function suggestEdits(call: string, { resource, key, suggestions }: EditSuggestions): void {
    if (suggested.has(call)) return;
    suggested.add(call);
    for (const offer of offers) {
        const shared = offer.suggest && offer.read();
        if (shared?.type === 'form' && shared.resource === resource && String(shared.key ?? '') === String(key ?? ''))
            offer.suggest!(suggestions);
    }
}

// The page's own reference goes with a message until the user takes it off. A selection and a form wait until the user
// turns them on, since they share more than where the user is.
function isSharedByDefault({ type }: Pick<ContextOffer, 'type'>): boolean {
    return type === 'record' || type === 'list' || type === 'screen';
}

// The values of a form that travel with it, since only the browser has them: those of the fields that it shows, but a
// password and a file, which the server drops too.
export function sharedFormValues(fields: FormField[], values: FormValues): FormValues {
    const shared = fields.filter((field) => !isSecret(field));
    return Object.fromEntries(
        shared.flatMap((field) => (Object.hasOwn(values, field.name) ? [[field.name, values[field.name]]] : [])),
    );
}

// What a page shares: a list as it is filtered and sorted, a record, or a saved screen.
export function offerOf(
    component: string,
    place: ReturnType<typeof sharedPlace>,
    key: string | undefined,
    label: string | undefined,
    screen: SavedScreen | undefined,
): ContextOffer | undefined {
    if (!label) return undefined;
    if (component === 'Halogen/Resources/Index' && place) {
        return {
            type: 'list',
            resource: place.resource,
            label,
            read: () => ({ type: 'list', ...place, query: window.location.search.slice(1) }),
        };
    }
    if ((component === 'Halogen/Resources/Edit' || component === 'Halogen/Resources/View') && place && key) {
        return {
            type: 'record',
            resource: place.resource,
            key,
            label,
            read: () => ({ type: 'record', ...place, key }),
        };
    }
    if (component === 'Halogen/Screens/Show' && screen) {
        return { type: 'screen', key: screen.id, label, read: () => ({ type: 'screen', id: screen.id }) };
    }
    return undefined;
}
