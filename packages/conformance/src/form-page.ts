import type { ActionItem, Component, Resource, ResourceRecord } from '@halogenhq/core';
import { router, type ActiveVisit } from '@inertiajs/core';
import { waitFor } from '@testing-library/dom';
import { afterEach, beforeEach, expect, vi, type MockInstance } from 'vitest';
import type { SceneProps } from './case.gen';
import {
    click,
    get,
    labelled,
    message,
    recordVisits,
    sayVietnamese,
    server,
    settle,
    stage,
    type,
    type Visit,
} from './harness';
import { posts } from './posts';
import type { Mount } from './scene';

// A field's schema, without what most cases leave as it is.
export type Field = { component: string } & Record<string, unknown>;

type FormPage = {
    // An edit page with a record, and a create page without one, unless it says.
    page?: 'view';
    record?: ResourceRecord;
    props?: SceneProps;
    resource?: Partial<Resource>;
    headerActions?: ActionItem[];
};

const ELSEWHERE = 'Elsewhere';

const saves = (['resources.form.save', 'resources.form.create'] as const).flatMap((key) => [
    message({ message: key }),
    sayVietnamese(key),
]);

// Registers the hooks of the create and edit pages that the form's suites show, whose server validates everything and
// answers what `server` says. A test reads what a field wrote as the form's own save sends it.
export function formPage(mount: Mount) {
    const scene = stage(mount);
    const visits = recordVisits();
    const { requests, answers, holds } = server();
    let validation: MockInstance<typeof fetch>;
    const validations: Request[] = [];
    beforeEach(() => {
        validations.length = 0;
        // Inertia keeps a form's draft for the page that the user comes back to, which no test shares with the next.
        vi.spyOn(router, 'restore').mockReturnValue(undefined);
        vi.spyOn(router, 'remember').mockImplementation(() => {});
        validation = vi.spyOn(globalThis, 'fetch').mockImplementation(async (input, init) => {
            validations.push(new Request(new URL(input as string, location.href), init));
            const headers = { Precognition: 'true', 'Precognition-Success': 'true' };
            return new Response(null, { status: 204, headers });
        });
    });
    afterEach(() => {
        vi.mocked(router.restore).mockRestore();
        vi.mocked(router.remember).mockRestore();
        validation.mockRestore();
    });

    async function show(components: Field[], { page, record, props, resource, headerActions = [] }: FormPage = {}) {
        await scene.show({
            resourcePage: page ?? (record ? 'edit' : 'create'),
            resource: {
                ...posts,
                // The page's title, whatever the fields hold.
                recordTitleAttribute: 'id',
                ...resource,
                form: { columns: { default: 1 }, ...resource?.form, components: components as unknown as Component[] },
            },
            record: record && { id: 1, ...record },
            headerActions,
            props,
        });
    }

    // The visit that the form asks for as the user saves it, still waiting for its answer.
    async function save(): Promise<Visit> {
        const count = visits.length;
        await click(await get('button', new RegExp(`^(${saves.join('|')})$`)));
        await waitFor(() => expect(visits.length, 'the form saves').toBeGreaterThan(count));
        return visits.at(-1)!;
    }

    // What the form sends as the user saves it.
    async function saved(): Promise<Record<string, unknown>> {
        const { data, options } = await save();
        options.onFinish?.({} as ActiveVisit);
        return data as Record<string, unknown>;
    }

    return {
        ...scene,
        visits,
        requests,
        // What the form asked the server to validate, as the user leaves a field.
        validations,
        answers,
        holds,
        show,
        save,
        saved,
        // Saves the form, which the server refuses with `errors`.
        async refused(errors: Record<string, string>) {
            const { options } = await save();
            options.onStart?.({} as never);
            await settle();
            await options.onError?.(errors, {} as never);
            options.onFinish?.({} as ActiveVisit);
            await settle();
        },
        // Shows the field `title`, labelled “Title”, of a record that holds `value`.
        async field(field: Field, value: unknown = null, page: FormPage = {}) {
            const shown = { name: 'title', label: 'Title', required: false, ...field };
            const elsewhere = {
                component: 'TextInput',
                name: 'elsewhere',
                label: ELSEWHERE,
                required: false,
                live: {},
            };
            await show([shown, elsewhere], { ...page, record: { [shown.name]: value, ...page.record } });
        },
        // What the field `title` writes, as a save sends it.
        async written(name = 'title'): Promise<unknown> {
            return (await saved())[name];
        },
        // Writes `state` from elsewhere than its fields, as the hook of a live field does. `items` are the lists whose
        // items the hook changed.
        async set(state: Record<string, unknown>, items?: Record<string, (number | null)[]>) {
            answers(({ url }) => (url.endsWith('/form-state') ? { state, items, fields: {} } : []));
            const count = requests.length;
            const input = await labelled(ELSEWHERE);
            await type(input, `${input.value}.`);
            await waitFor(() => expect(requests.length).toBeGreaterThan(count));
        },
    };
}
