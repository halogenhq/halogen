// @vitest-environment jsdom
import type { Broadcasting } from '@halogenhq/core';
import { http } from '@inertiajs/core';
import { describe, expect, it, vi } from 'vitest';
import { connectRealtime } from '@/lib/realtime';

type Authorize = (
    params: { socketId: string; channelName: string },
    callback: (error: Error | null, data: unknown) => void,
) => void;

const settings = vi.hoisted(() => ({ authorize: undefined as Authorize | undefined }));

vi.mock('pusher-js', () => ({
    default: class {
        connection = { socket_id: null, bind: () => {}, unbind: () => {} };

        constructor(_key: string, options: { channelAuthorization: { customHandler: Authorize } }) {
            settings.authorize = options.channelAuthorization.customHandler;
        }

        subscribe() {}

        channel() {}

        unsubscribe() {}
    },
}));

vi.mock('@inertiajs/core', async (original) => ({
    ...(await original<typeof import('@inertiajs/core')>()),
    configureLive: () => {},
}));

const broadcasting = (authEndpoint: string): Broadcasting => ({
    key: 'key',
    wsHost: 'localhost',
    wsPort: 8080,
    forceTls: false,
    authEndpoint,
});

describe('the realtime connection', () => {
    it("authorizes each channel at the route of the page shown, which follows a visit to another tenant's page", async () => {
        const request = vi.fn().mockResolvedValue({ data: '{"auth":"key:signature"}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await connectRealtime(broadcasting('/admin/forge/broadcasting/auth'));
        const authorize = async (channelName: string) => {
            await new Promise((resolve) => settings.authorize?.({ socketId: '1.2', channelName }, resolve));
            return request.mock.lastCall?.[0].url;
        };

        expect(await authorize('private-halogen.admin.1.posts')).toBe('/admin/forge/broadcasting/auth');

        // Inertia announces the next page before it subscribes to that page's channels.
        const page = { props: { panel: { broadcasting: broadcasting('/admin/anvil/broadcasting/auth') } } };
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', { detail: { page } }));
        expect(await authorize('private-halogen.admin.2.posts')).toBe('/admin/anvil/broadcasting/auth');

        // A partial reload's page carries no panel, and keeps the route.
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', { detail: { page: { props: {} } } }));
        expect(await authorize('private-halogen.admin.2.posts.7')).toBe('/admin/anvil/broadcasting/auth');
    });
});
