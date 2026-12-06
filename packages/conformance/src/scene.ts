import type {
    Form,
    Infolist,
    Operation,
    OptionLabels,
    RecordActionState,
    Resource,
    ResourceRecord,
} from '@halogenhq/core';

/**
 * The page's props beside a form's, an infolist's or a list's schema: the entries' URLs, the labels of the options
 * that a select shows, the errors of a failed save, and what the form's actions that run on the server are for the
 * user.
 */
export type SceneProps = {
    entryUrls?: Record<string, string>;
    optionLabels?: OptionLabels;
    errors?: Record<string, string>;
    formActions?: Record<string, RecordActionState>;
};

/** A resource's form, on the page of `operation`, over `record`. */
export type FormScene = {
    form: Form;
    operation: Operation;
    record: ResourceRecord;
    props?: SceneProps;
};

/** A record's infolist, as its View page shows it. */
export type InfolistScene = { infolist: Infolist; record: ResourceRecord; props?: SceneProps };

/**
 * A resource's list page over `records`, each of which allows everything: every ability, every record action and every
 * bulk action, and the user may run each of the toolbar's actions that run on no record. A table with header actions
 * is a relation manager's, which its owner's page shows.
 */
export type ListScene = { resource: Resource; records: ResourceRecord[]; props?: SceneProps };

/**
 * What a renderer renders for a case, on a page of the panel at `/admin`, in `en`, with Halogen's `en` catalog: a
 * form, an infolist or a list.
 */
export type Scene = FormScene | InfolistScene | ListScene;

/** Unmounts what a mount rendered. */
export type Unmount = () => void | Promise<void>;

/**
 * The renderer's binding of the suites: it renders `scene` into `container`, which is in the document, with the
 * renderer's own components, as the panel's pages render them, and resolves once it has rendered, to the function that
 * unmounts it.
 */
export type Mount = (scene: Scene, container: HTMLElement) => Unmount | Promise<Unmount>;
